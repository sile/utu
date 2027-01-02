//! The I/O edge of `utu edit`: the poll loop, the raw terminal, and frame
//! diffing.
//!
//! This module is compiled into the binary only (`mod app;` in `main.rs`);
//! the library stays Sans I/O. It owns the [`tuinix::TerminalDriver`], reads
//! input bytes, turns them into [`tuinix::Input`] values, hands them to the
//! library's action resolver, and writes the library's next frame.
//!
//! The one timeout is for the lone `ESC` byte: `tuinix`'s decoder holds it
//! back because it cannot tell Escape from the start of a sequence, so the
//! loop waits [`ESCAPE_TIMEOUT_MS`] and then commits it.

use std::io::{Read, Write};

/// How long to wait for the rest of an escape sequence before a lone `ESC`
/// byte is treated as the Escape key.
const ESCAPE_TIMEOUT_MS: libc::c_int = 50;

/// Owns the terminal edge and drives the editor until the user quits.
#[derive(Debug)]
pub struct App {
    driver: tuinix::TerminalDriver,
    input: tuinix::InputDecoder,
    prev_frame: Option<tuinix::Frame>,
    state: utu::EditState,
    exit: bool,
    /// The message the message line shows, such as a failed write. `None`
    /// leaves the line empty.
    message: Option<String>,
}

impl App {
    /// Takes over the terminal and edits `state`.
    ///
    /// The caller has already loaded and checked the document and built the
    /// state, so a bad path or item fails before the terminal is taken.
    pub fn new(state: utu::EditState) -> std::io::Result<Self> {
        let mut driver = tuinix::TerminalDriver::new()?;
        // Mouse reporting is a convenience, not a requirement: a terminal
        // that refuses it still edits fine from the keyboard, so the failure
        // is not fatal and goes on the message line.
        let message = match driver.enable_mouse_reporting() {
            Ok(()) => None,
            Err(error) => Some(format!("mouse unavailable: {error}")),
        };
        Ok(Self {
            driver,
            input: tuinix::InputDecoder::new(),
            prev_frame: None,
            state,
            exit: false,
            message,
        })
    }

    /// Runs the poll loop until the user quits.
    pub fn run(mut self) -> std::io::Result<()> {
        let mut fds = [
            libc::pollfd {
                fd: self.driver.resize_signal_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: self.driver.input_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
        ];

        while !self.exit {
            self.render()?;

            // A lone `ESC` byte is ambiguous, so wait only briefly while one
            // is held so it is reported as Escape promptly.
            let timeout = if self.input.has_uncommitted_escape() {
                ESCAPE_TIMEOUT_MS
            } else {
                -1
            };
            #[expect(
                unsafe_code,
                reason = "libc::poll is the only way to wait on the resize and input fds at once"
            )]
            let n = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, timeout) };
            if n < 0 {
                let error = std::io::Error::last_os_error();
                // `poll` is never restarted by `SA_RESTART`, so SIGWINCH makes
                // it return `EINTR`; the resize byte is already in the pipe,
                // so retry.
                if error.kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(error);
            }

            if fds
                .iter()
                .any(|fd| fd.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0)
            {
                return Err(std::io::Error::other("terminal closed"));
            }

            if n == 0 {
                self.input.commit_escape();
            }

            if fds[0].revents & libc::POLLIN != 0 {
                self.driver.handle_resize_signal()?;
            }

            if fds[1].revents & libc::POLLIN != 0 {
                self.read_input()?;
            }

            while let Some(input) = self.input.next() {
                self.handle_input(input);
            }
        }

        Ok(())
    }

    fn read_input(&mut self) -> std::io::Result<()> {
        let mut raw = [0u8; 256];
        loop {
            match self.driver.read(&mut raw) {
                Ok(n @ 1..) => self.input.feed(&raw[..n]),
                Ok(_) => break,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn handle_input(&mut self, input: tuinix::Input) {
        if let tuinix::Input::Mouse(mouse) = input {
            self.handle_mouse(mouse);
            return;
        }
        match self.state.mode() {
            utu::Mode::Neutral => {
                if let Some(action) = utu::action_for_input(&input) {
                    self.handle_neutral_action(action);
                }
            }
            utu::Mode::Transform => {
                if let Some(action) = utu::transform_action_for_input(&input) {
                    self.handle_action(action);
                }
            }
        }
    }

    /// Carries out a neutral editor's action: the keys that need the
    /// terminal or the file (`CtrlC`, `Save`), undo and redo with their
    /// message, and a `TransformToggle` that says why it did nothing when
    /// there is no mark to enter the mode on.
    fn handle_neutral_action(&mut self, action: utu::EditAction) {
        match action {
            utu::EditAction::Neutral(utu::NeutralAction::CtrlC) => self.exit = true,
            utu::EditAction::Neutral(utu::NeutralAction::Save) => self.save(),
            utu::EditAction::Neutral(utu::NeutralAction::TransformToggle) => {
                // Entering needs a mark; with none the key does nothing and
                // says why, as `Cut` and `Paste` with no mark do.
                if self.state.marked().is_empty() {
                    self.message = Some("no mark".to_owned());
                } else {
                    utu::apply_action(&mut self.state, action);
                    self.message = None;
                }
            }
            action => self.handle_action(action),
        }
    }

    /// Carries out an action that needs nothing of the terminal: a quit key
    /// (`CtrlC`), undo and redo with their message on the message line, and
    /// any edit the state takes of its own. An edit clears the message of a
    /// failed write or a missing mouse: the user has moved on.
    fn handle_action(&mut self, action: utu::EditAction) {
        match action {
            utu::EditAction::Neutral(utu::NeutralAction::CtrlC)
            | utu::EditAction::Transform(utu::TransformAction::CtrlC) => self.exit = true,
            utu::EditAction::Neutral(utu::NeutralAction::Undo)
            | utu::EditAction::Transform(utu::TransformAction::Undo) => {
                utu::apply_action(&mut self.state, action);
                self.message = Some(history_message(&self.state, "undo"));
            }
            utu::EditAction::Neutral(utu::NeutralAction::Redo)
            | utu::EditAction::Transform(utu::TransformAction::Redo) => {
                utu::apply_action(&mut self.state, action);
                self.message = Some(history_message(&self.state, "redo"));
            }
            action => {
                let report = utu::apply_action(&mut self.state, action);
                self.message = report.map(report_message);
            }
        }
    }

    /// Carries out a mouse event: a left press inside the canvas is turned
    /// into a cell of the sprite, the cursor moves there and the neutral
    /// editor presses the tool there. Other buttons, the wheel, clicks
    /// outside the canvas and drags are ignored without a message, so a stray
    /// click cannot bury the message line.
    ///
    /// In the transform mode there is no tool: the click is the cursor move
    /// and with it the mark's move, as the mode's click is.
    fn handle_mouse(&mut self, mouse: tuinix::MouseInput) {
        if mouse.kind != tuinix::MouseInputKind::LeftPress {
            return;
        }
        let screen = utu::EditScreen::new(&self.state, self.driver.size());
        if let Some(cell) = screen.cell_at(mouse.position) {
            utu::apply_action(
                &mut self.state,
                utu::EditAction::Neutral(utu::NeutralAction::CursorTo(cell)),
            );
            let report = match self.state.mode() {
                utu::Mode::Neutral => utu::apply_action(
                    &mut self.state,
                    utu::EditAction::Neutral(utu::NeutralAction::Press),
                ),
                utu::Mode::Transform => None,
            };
            self.message = report.map(report_message);
        }
    }

    /// Writes the document back over its file when it has unsaved changes,
    /// and marks it saved, saying so on the message line; a write that
    /// fails leaves it unsaved and the error goes on the message line, so
    /// `s` can be tried again. An unchanged document writes nothing and
    /// says nothing.
    fn save(&mut self) {
        if !self.state.is_dirty() {
            return;
        }
        // `DocumentPath` gives its text, not an `AsRef<Path>`, so the
        // `std::fs::write` call passes `as_str()`.
        let path = self.state.sprite().path();
        let text = self.state.save_text();
        // The document is written straight over the file: a crash mid-write
        // can leave it broken, but the document is in git. The text is built
        // before the file is touched, so a failure to build it writes
        // nothing.
        match std::fs::write(path.as_str(), text.as_bytes()) {
            Ok(()) => {
                self.state.mark_saved();
                self.message = Some("saved".to_owned());
            }
            Err(error) => {
                self.message = Some(format!("cannot write `{}`: {error}", path.as_str()));
            }
        }
    }

    fn render(&mut self) -> std::io::Result<()> {
        let screen = utu::EditScreen::new(&self.state, self.driver.size())
            .with_message(self.message.as_deref());
        let frame = screen.frame();
        let cursor = screen.cursor();
        let out = frame.render(self.prev_frame.as_ref(), cursor);
        self.driver.write_all(&out)?;
        self.driver.flush()?;
        self.prev_frame = Some(frame);
        Ok(())
    }
}

/// The message an edit report puts on the message line.
fn report_message(report: utu::EditReport) -> String {
    match report {
        utu::EditReport::NothingPicked => "nothing picked".to_owned(),
        utu::EditReport::PickDropped => "pick dropped".to_owned(),
    }
}

/// The message undo or redo puts on the message line: what `done` did, how
/// many edits can still be undone and how many undone edits can be redone.
///
/// The counts come after the word as `undo 2 (1 redo)`; a redo count of 0 is
/// left out, so the line reads `undo 2` after undone edits were taken past
/// or after the last undo.
fn history_message(state: &utu::EditState, done: &str) -> String {
    let (undo, redo) = state.history();
    if redo == 0 {
        format!("{done} {undo}")
    } else {
        format!("{done} {undo} ({redo} redo)")
    }
}
