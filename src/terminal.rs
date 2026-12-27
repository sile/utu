//! Turning a drawn picture into a frame of terminal cells.

/// How a pixel is written as terminal cells.
///
/// Both styles show the picture in roughly square pixels and differ in the
/// size they come out at and whether the background colour is needed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TerminalCellStyle {
    /// Two pixel rows per text row, the upper as the background colour and
    /// the lower as the foreground colour of a lower half block `▄`.
    #[default]
    HalfBlock,
    /// One pixel row per text row, each pixel as two `█` cells carrying the
    /// foreground colour and no background colour.
    FullBlock,
}

/// Converts `frame` into a `tuinix::Frame` of terminal cells.
///
/// A pixel with `a == 0` is transparent and leaves its cell blank; a pixel
/// with `a > 0`, including a partly transparent one, gets its `r`, `g` and `b`
/// as they are.
///
/// With [`TerminalCellStyle::HalfBlock`] an odd number of pixel rows leaves
/// the last cell's lower half blank. With [`TerminalCellStyle::FullBlock`]
/// every pixel is two `█` cells side by side.
///
/// In the half-block style a half that is transparent is written white
/// rather than left unstyled: a lower half block `▄` shows the background
/// on top and the foreground on bottom, so a top-only pixel needs its
/// foreground set or the terminal's default foreground shows through below
/// it.
pub fn to_terminal_frame(frame: &utul::Frame, style: TerminalCellStyle) -> tuinix::Frame {
    match style {
        TerminalCellStyle::HalfBlock => half_block(frame),
        TerminalCellStyle::FullBlock => full_block(frame),
    }
}

/// The colour a transparent half of a lower half block is written as: white,
/// the same as a `⬜` pixel, so the lower half is not the terminal's default
/// foreground (black on a dark theme).
const WHITE: utul::Rgba = utul::Rgba {
    r: 255,
    g: 255,
    b: 255,
    a: 255,
};

/// Converts `frame` in the half-block style.
fn half_block(frame: &utul::Frame) -> tuinix::Frame {
    let width = frame.width as usize;
    let height = frame.height as usize;
    let rows = height.div_ceil(2);
    let mut cells = tuinix::Frame::new(tuinix::Size { rows, cols: width });
    for row in 0..rows {
        for x in 0..width {
            let top = pixel(frame, x, row * 2).filter(|p| p.a > 0);
            let bottom = pixel(frame, x, row * 2 + 1).filter(|p| p.a > 0);
            if top.is_none() && bottom.is_none() {
                continue;
            }
            let top = top.unwrap_or(WHITE);
            let bottom = bottom.unwrap_or(WHITE);
            let style = tuinix::Style::new()
                .bg_color(tuinix::Color::Rgb(top.r, top.g, top.b))
                .fg_color(tuinix::Color::Rgb(bottom.r, bottom.g, bottom.b));
            let ch = tuinix::Char::new('▄', 1, style).expect("▄ is not a control character");
            cells.put_char(tuinix::Position { row, col: x }, ch);
        }
    }
    cells
}

/// Converts `frame` in the full-block style.
fn full_block(frame: &utul::Frame) -> tuinix::Frame {
    let width = frame.width as usize;
    let height = frame.height as usize;
    let mut cells = tuinix::Frame::new(tuinix::Size {
        rows: height,
        cols: width * 2,
    });
    for y in 0..height {
        for x in 0..width {
            let Some(p) = pixel(frame, x, y).filter(|p| p.a > 0) else {
                continue;
            };
            let style = tuinix::Style::new().fg_color(tuinix::Color::Rgb(p.r, p.g, p.b));
            let ch = tuinix::Char::new('█', 1, style).expect("█ is not a control character");
            cells.put_char(tuinix::Position { row: y, col: x * 2 }, ch);
            cells.put_char(
                tuinix::Position {
                    row: y,
                    col: x * 2 + 1,
                },
                ch,
            );
        }
    }
    cells
}

/// The pixel at `(x, y)`, or `None` when `y` is past the frame.
fn pixel(frame: &utul::Frame, x: usize, y: usize) -> Option<utul::Rgba> {
    if y >= frame.height as usize {
        return None;
    }
    let at = y * frame.width as usize + x;
    Some(frame.pixels[at])
}
