//! Painting [`EditState`] onto a `tuinix::Frame`.
//!
//! [`EditScreen`] is the whole screen for one size: it lays out the canvas,
//! the legend, the status line and the message line, and gives back the
//! frame and the cursor position to pass to `Frame::render`. It is a pure
//! value apart from the state it borrows, so the layout is tested without a
//! terminal. This module so far has the canvas, the part the sprite is drawn
//! on; the legend, the status line and the message line come later.

use crate::edit_state::EditState;

/// The glyph an ink cell (`⬛`) is drawn with.
const INK: char = '⬛';

/// The glyph a blank cell (`⬜`) is drawn with.
const BLANK: char = '⬜';

/// How many terminal columns a cell takes: `⬛` and `⬜` are both two
/// columns wide.
const CELL_WIDTH: usize = 2;

/// One screen of the editor for a given terminal size.
///
/// Built from the state and the size the terminal reports; `frame()` paints
/// everything the screen shows, and `cursor()` gives the position the
/// terminal cursor sits on, for `Frame::render(&prev, cursor)`.
#[derive(Debug)]
pub struct EditScreen<'state> {
    state: &'state EditState,
    size: tuinix::Size,
}

impl<'state> EditScreen<'state> {
    /// Makes the screen showing `state` on a terminal of `size`.
    pub fn new(state: &'state EditState, size: tuinix::Size) -> Self {
        Self { state, size }
    }

    /// The terminal size the screen was laid out for.
    pub fn size(&self) -> tuinix::Size {
        self.size
    }

    /// Paints every part of the screen.
    ///
    /// Only the canvas is painted so far; the legend, the status line and
    /// the message line come later.
    pub fn frame(&self) -> tuinix::Frame {
        self.canvas()
    }

    /// Paints the canvas: the sprite centred on the space above the lower
    /// bands, or at the top-left corner when it is larger than that space,
    /// its cells clipped at the canvas edge.
    ///
    /// The sprite is centred rounding down where the space left over is odd.
    /// A cell is drawn as `⬛` (ink) or `⬜` (blank), two terminal columns
    /// wide.
    fn canvas(&self) -> tuinix::Frame {
        let mut frame = tuinix::Frame::new(self.size);
        let canvas = self.canvas_size();
        let origin = sprite_origin(self.state.size(), canvas);
        let style = tuinix::Style::new();
        for (y, line) in self.state.cells().lines().iter().enumerate() {
            let row = origin.row + y;
            if row >= canvas.rows {
                break;
            }
            for (x, pixel) in line.pixels().iter().enumerate() {
                let col = origin.col + x * CELL_WIDTH;
                let glyph = match pixel {
                    utul::SpritePixel::Ink => INK,
                    utul::SpritePixel::Blank => BLANK,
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
        frame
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
        let row = origin.row + self.state.y() as usize;
        let col = origin.col + self.state.x() as usize * CELL_WIDTH;
        let position = tuinix::Position { row, col };
        let fits = position.row < canvas.rows && position.col + CELL_WIDTH <= canvas.cols;
        fits.then_some(position)
    }

    /// The size of the canvas: everything above the lower bands. The bands
    /// are not drawn yet, so for now it is the whole screen.
    fn canvas_size(&self) -> tuinix::Size {
        self.size
    }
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
