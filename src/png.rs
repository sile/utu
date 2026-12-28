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
/// Every pixel is written as a `scale` by `scale` block of copies of itself,
/// so a small picture comes out large enough to look at; a transparent pixel
/// stays transparent (the alpha channel is the frame's own), and nothing is
/// premultiplied or blended.
///
pub fn encode(item: &DrawableItem, scale: std::num::NonZeroU32) -> Result<Vec<u8>, PngError> {
    let duration = item.duration().get();
    if duration == 0 {
        let error = item.draw(0).expect_err("a picture of length 0 has no tick");
        return Err(PngError::from(error));
    }
    if duration == 1 {
        let frame = item.draw(0)?;
        let (width, height) = non_zero_size(&frame, 0)?;
        let (width, height) = scaled_size(width, height, scale, 0)?;
        let pixels = scaled_rgba8(&frame, width, height, scale);
        let image = nopng::Image {
            width,
            height,
            pixel_format: nopng::PixelFormat::Rgba8,
            pixels,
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
        let (width, height) = scaled_size(width, height, scale, tick)?;
        let pixels = scaled_rgba8(&frame, width, height, scale);
        frames.push(nopng::Frame { pixels, delay });
    }
    let (width, height) = size.expect("duration is at least 2, so there are frames");
    let (width, height) = scaled_size(width, height, scale, 0)?;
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

/// The scaled size of a frame: `width` and `height` each times `scale`, or
/// `FrameSize` when the product does not fit in an image.
fn scaled_size(
    width: std::num::NonZeroU32,
    height: std::num::NonZeroU32,
    scale: std::num::NonZeroU32,
    tick: u32,
) -> Result<(std::num::NonZeroU32, std::num::NonZeroU32), PngError> {
    let width = width.checked_mul(scale).ok_or(PngError::FrameSize {
        tick,
        width: u32::MAX,
        height: 0,
    })?;
    let height = height.checked_mul(scale).ok_or(PngError::FrameSize {
        tick,
        width: 0,
        height: u32::MAX,
    })?;
    Ok((width, height))
}

/// The frame's pixels as `nopng` RGBA8, each one repeated into a `scale` by
/// `scale` block, at the scaled size `width` by `height`. The channels are
/// kept as utul drew them, so a transparent pixel stays transparent.
fn scaled_rgba8(
    frame: &utul::Frame,
    width: std::num::NonZeroU32,
    height: std::num::NonZeroU32,
    scale: std::num::NonZeroU32,
) -> Vec<u8> {
    let scale = scale.get() as usize;
    let width = width.get() as usize;
    let height = height.get() as usize;
    let mut pixels = Vec::with_capacity(width * height * 4);
    let mut row = Vec::with_capacity(width * 4);
    for y in 0..frame.height as usize {
        let source = &frame.pixels[y * frame.width as usize..(y + 1) * frame.width as usize];
        row.clear();
        for pixel in source {
            let block = [pixel.r, pixel.g, pixel.b, pixel.a];
            for _ in 0..scale {
                row.extend_from_slice(&block);
            }
        }
        for _ in 0..scale {
            pixels.extend_from_slice(&row);
        }
    }
    pixels
}
