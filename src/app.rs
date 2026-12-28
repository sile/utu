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
        // is not fatal. The message line does not paint yet; the failure is
        // dropped until it does.
        let _ = driver.enable_mouse_reporting();
        Ok(Self {
            driver,
            input: tuinix::InputDecoder::new(),
            prev_frame: None,
            state,
            exit: false,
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
        let Some(action) = utu::action_for_input(&input) else {
            return;
        };
        match action {
            utu::EditAction::Quit | utu::EditAction::CtrlC => self.exit = true,
            // Saving needs to put the changed sprite back into the
            // `utul::Document`, which utul 0.0.2 has no method for yet; the
            // save step waits on its feedback item. Until then `s` does
            // nothing.
            utu::EditAction::Save => {}
            action => utu::apply_action(&mut self.state, action),
        }
    }

    /// Carries out a mouse event: a left press inside the canvas is turned
    /// into a cell of the sprite and the cursor moves there. Other buttons,
    /// the wheel, clicks outside the canvas and drags are ignored without a
    /// message, so a stray click cannot bury the message line.
    fn handle_mouse(&mut self, mouse: tuinix::MouseInput) {
        if mouse.kind != tuinix::MouseInputKind::LeftPress {
            return;
        }
        let screen = utu::EditScreen::new(&self.state, self.driver.size());
        if let Some(cell) = screen.cell_at(mouse.position) {
            utu::apply_action(&mut self.state, utu::EditAction::CursorTo(cell));
        }
    }

    fn render(&mut self) -> std::io::Result<()> {
        let screen = utu::EditScreen::new(&self.state, self.driver.size());
        let frame = screen.frame();
        let cursor = screen.cursor();
        let out = frame.render(self.prev_frame.as_ref(), cursor);
        self.driver.write_all(&out)?;
        self.driver.flush()?;
        self.prev_frame = Some(frame);
        Ok(())
    }
}
