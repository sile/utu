//! Painting [`EditState`] onto a `tuinix::Frame`.
//!
//! [`EditScreen`] is the whole screen for one size: it lays out the canvas,
//! the legend, the status line and the message line, and gives back the frame
//! and the cursor position to pass to `Frame::render`. It is a pure value
//! apart from the state it borrows, so the layout is tested without a
//! terminal.

use crate::edit_state::{EditState, Mode, Tool};

/// The glyph an ink cell (`⬛`) is drawn with.
const INK: char = '⬛';

/// The glyph a blank cell (`⬜`) is drawn with.
const BLANK: char = '⬜';

/// How many terminal columns a cell takes: `⬛` and `⬜` are both two
/// columns wide.
const CELL_WIDTH: usize = 2;

/// How many rows the lower bands take: the status line and the message line.
const BANDS_ROWS: usize = 2;

/// The style of the status line: reverse video over the whole row.
const STATUS_STYLE: tuinix::Style = tuinix::Style::new().reverse();

/// The style of a marked cell: reverse video, so the mark shows over the
/// cell's own glyph.
const MARK_STYLE: tuinix::Style = tuinix::Style::new().reverse();

/// The style of the cursor cell: underlined, on top of the mark when the
/// cell is marked too.
const CURSOR_STYLE: tuinix::Style = tuinix::Style::new().underline();

/// The style of a cell that is both marked and under the cursor: reverse
/// video for the mark and an underline for the cursor.
const MARKED_CURSOR_STYLE: tuinix::Style = tuinix::Style::new().reverse().underline();

/// The glyph a marked ink cell is drawn with: a red square, so a marked ink
/// cell shows its colour as well as its reverse video.
const MARKED_INK: char = '🟥';

/// The legend rows in `kk`'s format, the bottom border last: one binding per
/// row, a whole row as the user reads it, the left border `│` opening each
/// binding row and the corner `└` the bottom border with `Esc` in it. Only
/// the left border is drawn, so no row is closed on the right, as in `kk`.
/// The bindings are the first cut's keys in `edit_action.rs`, kept in step by
/// hand.
///
/// The neutral editor's legend.
const LEGEND: &[&str] = &[
    "│p ↑",
    "│n ↓",
    "│b ←",
    "│f →",
    "│␣ ink",
    "│⌫ blank",
    "│⏎ mark",
    "│0 point",
    "│1 line",
    "│2 rect",
    "│3 bucket",
    "│4 stroke",
    "│d mark-done",
    "│F fill",
    "│⇥ transform",
    "│x cut",
    "│c copy",
    "│y paste",
    "│^g cancel",
    "│u undo",
    "│^u redo",
    "│k click-mark",
    "│s save",
    "│^c quit",
    "└──── Esc ─────",
];

/// The transform mode's own legend: its own keys, with the same bottom
/// border as the neutral editor's. The mode's name is shown on the status
/// line.
const TRANSFORM_LEGEND: &[&str] = &[
    "│p ↑",
    "│n ↓",
    "│b ←",
    "│f →",
    "│h flip",
    "│v flip",
    "│r rotate",
    "│^g cancel",
    "│u undo",
    "│^u redo",
    "│^c quit",
    "│⇥ leave",
    "└──── Esc ─────",
];

/// The legend for the mode the editor is in.
fn legend_for(mode: Mode) -> &'static [&'static str] {
    match mode {
        Mode::Neutral => LEGEND,
        Mode::Transform => TRANSFORM_LEGEND,
    }
}

/// The name the status line shows for the active tool: the same spelling as
/// the tool's row in the legend.
fn tool_name(tool: Tool) -> &'static str {
    match tool {
        Tool::Point => "point",
        Tool::Line => "line",
        Tool::Rect => "rect",
        Tool::Bucket => "bucket",
        Tool::Stroke => "stroke",
    }
}

/// One screen of the editor for a given terminal size.
///
/// Built from the state and the size the terminal reports; `frame()` paints
/// everything the screen shows, and `cursor()` gives the position the
/// terminal cursor sits on, for `Frame::render(&prev, cursor)`.
#[derive(Debug)]
pub struct EditScreen<'state> {
    state: &'state EditState,
    size: tuinix::Size,
    message: Option<&'state str>,
}

impl<'state> EditScreen<'state> {
    /// Makes the screen showing `state` on a terminal of `size`.
    pub fn new(state: &'state EditState, size: tuinix::Size) -> Self {
        Self {
            state,
            size,
            message: None,
        }
    }

    /// Shows `message` on the message line, such as a failed write; `None`
    /// leaves the line empty.
    pub fn with_message(mut self, message: Option<&'state str>) -> Self {
        self.message = message;
        self
    }

    /// The terminal size the screen was laid out for.
    pub fn size(&self) -> tuinix::Size {
        self.size
    }

    /// Paints every part of the screen: the canvas at the top, the legend
    /// over it in the top-right corner, the status line and the message line
    /// at the bottom.
    pub fn frame(&self) -> tuinix::Frame {
        let mut frame = tuinix::Frame::new(self.size);
        self.paint_canvas(&mut frame);
        self.paint_legend(&mut frame);
        self.paint_status_line(&mut frame);
        self.paint_message_line(&mut frame);
        frame
    }

    /// Paints the canvas: the sprite centred on the space above the lower
    /// bands, or at the top-left corner when it is larger than that space,
    /// its cells clipped at the canvas edge.
    ///
    /// The sprite is centred rounding down where the space left over is odd.
    /// A cell is drawn as `⬛` (ink) or `⬜` (blank), two terminal columns
    /// wide. The cursor cell is underlined and a marked cell is drawn in
    /// reverse video, a marked ink cell as `🟥`; a cell that is both is
    /// reversed and underlined. The terminal cursor sits on the cursor cell
    /// as well.
    fn paint_canvas(&self, frame: &mut tuinix::Frame) {
        let canvas = self.canvas_size();
        let origin = sprite_origin(self.state.size(), canvas);
        let marked: std::collections::BTreeSet<utul::Position> =
            self.state.marked().into_iter().collect();
        let cursor = self.state.cursor();
        let plain = tuinix::Style::new();
        for (y, line) in self.state.cells().lines().iter().enumerate() {
            let row = origin.row + y;
            if row >= canvas.rows {
                break;
            }
            for (x, pixel) in line.pixels().iter().enumerate() {
                let col = origin.col + x * CELL_WIDTH;
                let position = utul::Position {
                    x: i32::try_from(x).expect("the cell's column fits an i32"),
                    y: i32::try_from(y).expect("the cell's row fits an i32"),
                };
                let is_marked = marked.contains(&position);
                let is_cursor = cursor == position;
                let style = match (is_marked, is_cursor) {
                    (true, true) => MARKED_CURSOR_STYLE,
                    (true, false) => MARK_STYLE,
                    (false, true) => CURSOR_STYLE,
                    (false, false) => plain,
                };
                let glyph = match (pixel, is_marked) {
                    (utul::SpritePixel::Ink, true) => MARKED_INK,
                    (utul::SpritePixel::Ink, false) => INK,
                    (utul::SpritePixel::Blank, _) => BLANK,
                };
                let ch = tuinix::Char::new(glyph, CELL_WIDTH, style)
                    .expect("a cell glyph is not a control character");
                let at = tuinix::Position { row, col };
                if !frame.fits(at, ch) {
                    break;
                }
                frame.put_char(at, ch);
            }
        }
    }

    /// Paints the legend in the top-right corner, over the canvas: the rows
    /// of [`LEGEND`] as they are written, painted into a frame of the
    /// legend's size and pasted whole so the gaps beside the rows are blank
    /// rather than whatever is underneath.
    ///
    /// Paints nothing when the screen cannot hold the legend whole: a legend
    /// clipped to fit would show chords without their labels. The legend is
    /// laid over the top of the screen, so it may cover part of the canvas
    /// when the sprite is large; the canvas is not shrunk for it. `Esc`
    /// hides it and shows it again.
    fn paint_legend(&self, frame: &mut tuinix::Frame) {
        if !self.state.is_legend_visible() {
            return;
        }
        let rows = legend_for(self.state.mode());
        let size = legend_size(rows);
        if size.rows > frame.size().rows || size.cols > frame.size().cols {
            return;
        }
        let mut legend = tuinix::Frame::new(size);
        let style = tuinix::Style::new();
        for (row, text) in rows.iter().enumerate() {
            let mut at = tuinix::Position { row, col: 0 };
            for c in text.chars() {
                let width = char_cols(c);
                if width == 0 {
                    continue;
                }
                let Some(ch) = tuinix::Char::new(c, width, style) else {
                    continue;
                };
                at = legend.put_char(at, ch);
            }
        }
        let origin = tuinix::Position {
            row: 0,
            col: frame.size().cols - size.cols,
        };
        frame.put_frame(origin, &legend);
    }

    /// Paints the status line, one row above the message line, in reverse
    /// video across the whole width: the item's name, the path, the cursor's
    /// row and column (1-based) in the `[path:row:col]` style, a `*` while
    /// there are unsaved changes, the active tool's name in the neutral
    /// editor, `click-mark` while it is on, and the mode's name when not
    /// neutral.
    ///
    /// The text is cut at the right edge, and the reverse video is padded
    /// across the width so the row reads as a bar.
    fn paint_status_line(&self, frame: &mut tuinix::Frame) {
        if frame.size().rows < BANDS_ROWS {
            return;
        }
        let row = frame.size().rows - BANDS_ROWS;
        let path = self.state.sprite().path().as_str();
        let name = self.state.sprite().local_name();
        let cursor = self.state.cursor();
        let x = cursor.x + 1;
        let y = cursor.y + 1;
        let dirty = if self.state.is_dirty() { "*" } else { "" };
        let mode = match self.state.mode() {
            Mode::Neutral => tool_name(self.state.tool()),
            Mode::Transform => "transform",
        };
        let click_mark = if self.state.is_click_mark() {
            " click-mark"
        } else {
            ""
        };
        let text = format!("[{path}:{y}:{x}] {name}{dirty} {mode}{click_mark}");
        let width = frame.size().cols;
        let mut at = tuinix::Position { row, col: 0 };
        for c in text.chars().take(width) {
            let ch =
                tuinix::Char::new(c, 1, STATUS_STYLE).expect("a status glyph is not a control");
            at = frame.put_char(at, ch);
        }
        while at.col < width {
            let ch = tuinix::Char::new(' ', 1, STATUS_STYLE)
                .expect("a space is not a control character");
            at = frame.put_char(at, ch);
        }
    }

    /// Paints the message line, the bottom row: empty when there is nothing
    /// to say. A write failure and the message of undo or redo come here.
    fn paint_message_line(&self, frame: &mut tuinix::Frame) {
        let Some(message) = self.message else {
            return;
        };
        if frame.size().rows < BANDS_ROWS {
            return;
        }
        let row = frame.size().rows - 1;
        let style = tuinix::Style::new();
        let width = frame.size().cols;
        let mut at = tuinix::Position { row, col: 0 };
        for c in message.chars().take(width) {
            let ch = tuinix::Char::new(c, 1, style).expect("a message glyph is not a control");
            at = frame.put_char(at, ch);
        }
    }

    /// The position of the cursor cell on the screen, for the terminal
    /// cursor to sit on, or `None` when it is clipped away or the sprite
    /// has no cell.
    pub fn cursor(&self) -> Option<tuinix::Position> {
        let size = self.state.size();
        if size.width() == 0 || size.height() == 0 {
            return None;
        }
        let canvas = self.canvas_size();
        let origin = sprite_origin(size, canvas);
        let cursor = self.state.cursor();
        let row = origin.row + cursor.y as usize;
        let col = origin.col + cursor.x as usize * CELL_WIDTH;
        let position = tuinix::Position { row, col };
        let fits = position.row < canvas.rows && position.col + CELL_WIDTH <= canvas.cols;
        fits.then_some(position)
    }

    /// The sprite cell under the screen position `at`, or `None` when the
    /// position is outside the canvas or outside the sprite's cells.
    ///
    /// A cell is two terminal columns wide and left-aligned, so the canvas
    /// origin is taken off first and the column halved; the origin is the
    /// same centring and clipping the canvas is drawn with.
    pub fn cell_at(&self, at: tuinix::Position) -> Option<utul::Position> {
        let size = self.state.size();
        if size.width() == 0 || size.height() == 0 {
            return None;
        }
        let canvas = self.canvas_size();
        if at.row >= canvas.rows || at.col >= canvas.cols {
            return None;
        }
        let origin = sprite_origin(size, canvas);
        if at.row < origin.row || at.col < origin.col {
            return None;
        }
        let x = (at.col - origin.col) / CELL_WIDTH;
        let y = at.row - origin.row;
        if x >= size.width() as usize || y >= size.height() as usize {
            return None;
        }
        Some(utul::Position {
            x: i32::try_from(x).ok()?,
            y: i32::try_from(y).ok()?,
        })
    }

    /// The size of the canvas: everything above the lower bands.
    fn canvas_size(&self) -> tuinix::Size {
        tuinix::Size {
            rows: self.size.rows.saturating_sub(BANDS_ROWS),
            cols: self.size.cols,
        }
    }
}

/// The size the legend rows need: the number of rows and the width of the
/// widest row in terminal columns.
fn legend_size(rows: &[&str]) -> tuinix::Size {
    let cols = rows
        .iter()
        .map(|row| unicode_width::UnicodeWidthStr::width(*row))
        .max()
        .unwrap_or(0);
    tuinix::Size {
        rows: rows.len(),
        cols,
    }
}

/// How many terminal columns `c` takes: tuinix trusts the width it is given
/// and does not measure, so the legend measures its glyphs here.
fn char_cols(c: char) -> usize {
    unicode_width::UnicodeWidthChar::width(c).unwrap_or(0)
}

/// Where the sprite's top-left corner goes in a canvas of `canvas`:
/// centred, or the top-left corner of the canvas when the sprite is larger
/// than it in a direction.
fn sprite_origin(sprite: utul::Size, canvas: tuinix::Size) -> tuinix::Position {
    let width = sprite.width() as usize * CELL_WIDTH;
    let height = sprite.height() as usize;
    let col = canvas.cols.saturating_sub(width) / 2;
    let row = canvas.rows.saturating_sub(height) / 2;
    tuinix::Position { row, col }
}
