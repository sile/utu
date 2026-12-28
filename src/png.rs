//! Encoding drawn frames as a PNG file.

use crate::frame::{DrawError, DrawableItem};

/// Why a picture could not be encoded as a PNG.
#[derive(Debug)]
pub enum PngError {
    /// An item of a document could not be drawn.
    Draw(DrawError),
    /// A frame has a size the first frame does not, or a size of 0, so an
    /// animation cannot hold every frame on one canvas.
    FrameSize {
        /// The tick of the frame that does not fit.
        tick: u32,
        /// The width of the frame, or of the first frame when it is 0 wide.
        width: u32,
        /// The height of the frame, or of the first frame when it is 0 tall.
        height: u32,
    },
    /// `nopng` refused the pixels.
    Encode(Box<nopng::Error>),
}

impl std::fmt::Display for PngError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Draw(error) => write!(f, "{error}"),
            Self::FrameSize {
                tick,
                width,
                height,
            } => {
                if *width == 0 || *height == 0 {
                    write!(f, "cannot export a {width}x{height} image")
                } else {
                    write!(
                        f,
                        "frame {tick} is {width}x{height}, but the earlier frames are a different size"
                    )
                }
            }
            Self::Encode(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for PngError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Draw(error) => Some(error),
            Self::Encode(error) => Some(error.as_ref()),
            Self::FrameSize { .. } => None,
        }
    }
}

impl From<DrawError> for PngError {
    fn from(error: DrawError) -> Self {
        Self::Draw(error)
    }
}

/// Encodes every tick of `item` as PNG bytes.
///
/// A picture of length 1 is a still and becomes a plain PNG of tick 0; a
/// picture of longer is an animation and becomes an animated PNG with one
/// frame per tick, each lasting `1 / timescale` seconds and playing forever.
/// A picture of length 0 has no tick to draw, so it is the `TickPastEnd` error
/// `draw` gives.
///
/// The pixels are written as drawn: a transparent pixel stays transparent
/// (the alpha channel is the frame's own), and nothing is premultiplied or
/// scaled.
///
pub fn encode(item: &DrawableItem) -> Result<Vec<u8>, PngError> {
    let duration = item.duration().get();
    if duration == 0 {
        let error = item.draw(0).expect_err("a picture of length 0 has no tick");
        return Err(PngError::from(error));
    }
    if duration == 1 {
        let frame = item.draw(0)?;
        let (width, height) = non_zero_size(&frame, 0)?;
        let image = nopng::Image {
            width,
            height,
            pixel_format: nopng::PixelFormat::Rgba8,
            pixels: pixels_rgba8(&frame),
        };
        return nopng::encode_image(&image).map_err(|error| PngError::Encode(Box::new(error)));
    }

    let delay = nopng::Delay {
        num: 1,
        den: std::num::NonZeroU16::new(item.timescale().get()).expect("a timescale is never 0"),
    };
    let mut frames = Vec::with_capacity(duration as usize);
    let mut size = None;
    for tick in 0..duration {
        let frame = item.draw(tick)?;
        let (width, height) = non_zero_size(&frame, tick)?;
        match size {
            Some(expected) if expected != (width, height) => {
                return Err(PngError::FrameSize {
                    tick,
                    width: width.get(),
                    height: height.get(),
                });
            }
            _ => size = Some((width, height)),
        }
        frames.push(nopng::Frame {
            pixels: pixels_rgba8(&frame),
            delay,
        });
    }
    let (width, height) = size.expect("duration is at least 2, so there are frames");
    let animation = nopng::Animation {
        width,
        height,
        pixel_format: nopng::PixelFormat::Rgba8,
        // A picture repeats: the timescale says how fast one tick goes, not
        // how many turns to play.
        play_count: nopng::PlayCount::Infinite,
        frames,
    };
    nopng::encode_animation(&animation).map_err(|error| PngError::Encode(Box::new(error)))
}

/// The size of `frame` as non-zero counts, or `FrameSize` if it is 0 wide or
/// 0 tall and can hold no pixels.
fn non_zero_size(
    frame: &utul::Frame,
    tick: u32,
) -> Result<(std::num::NonZeroU32, std::num::NonZeroU32), PngError> {
    let width = std::num::NonZeroU32::new(frame.width);
    let height = std::num::NonZeroU32::new(frame.height);
    match (width, height) {
        (Some(width), Some(height)) => Ok((width, height)),
        _ => Err(PngError::FrameSize {
            tick,
            width: frame.width,
            height: frame.height,
        }),
    }
}

/// The frame's pixels as `nopng` RGBA8, row by row: `r`, `g`, `b`, `a` with
/// the channels kept as utul drew them.
fn pixels_rgba8(frame: &utul::Frame) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(frame.pixels.len() * 4);
    for pixel in &frame.pixels {
        pixels.extend_from_slice(&[pixel.r, pixel.g, pixel.b, pixel.a]);
    }
    pixels
}
