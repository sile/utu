//! Drawing an item of a document as a frame of pixels.

use crate::load::{LoadError, load};

/// Why an item could not be drawn.
#[derive(Debug)]
pub enum DrawError {
    /// The document or one of the documents it names could not be loaded.
    Load(LoadError),
    /// No item of that name is in the root document.
    NotFound {
        /// The name that was asked for.
        name: String,
    },
    /// The name reaches an item that is neither a rendering nor a picture.
    WrongKind {
        /// The name that was asked for.
        name: String,
        /// The kind of the item it reaches.
        kind: utul::ItemKind,
    },
    /// utul refused to draw the item, including a tick past the end.
    Document(Box<utul::DocumentError>),
}

impl std::fmt::Display for DrawError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Load(error) => write!(f, "{error}"),
            Self::NotFound { name } => write!(f, "no item named `{name}`"),
            Self::WrongKind { name, kind } => {
                write!(f, "`{name}` is a {kind}, not a rendering or a picture")
            }
            Self::Document(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for DrawError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Load(error) => Some(error),
            Self::Document(error) => Some(error),
            Self::NotFound { .. } | Self::WrongKind { .. } => None,
        }
    }
}

impl From<LoadError> for DrawError {
    fn from(error: LoadError) -> Self {
        Self::Load(error)
    }
}

/// An item of a document ready to draw any tick of.
///
/// This holds the loaded library and the utul rendering to hand to
/// `Library::draw`: the name is resolved once, and every frame is drawn from
/// the same library, so the frames cannot disagree about what the name means.
#[derive(Debug)]
pub struct DrawableItem {
    library: utul::Library,
    rendering: utul::Rendering,
    duration: utul::Ticks,
    timescale: utul::Timescale,
}

impl DrawableItem {
    /// Resolves the item named `name` in the document it names.
    ///
    /// Every alias is followed with `Library::resolve_item`, and the item at
    /// the end of the chain decides how it is drawn: a rendering is handed to
    /// `Library::draw` with its own palettes, and a picture is handed a
    /// rendering built on the spot with no palettes (the default colours). The
    /// kind is read through `Item::as_rendering` and the picture accessors, so
    /// a `palette` that is not wrapped in a rendering is refused as
    /// `WrongKind`.
    pub fn new(name: &utul::ItemName) -> Result<Self, DrawError> {
        let library = load(name.path())?;
        let local = name.local_name();
        let resolved = library
            .resolve_item(name)
            .ok_or_else(|| DrawError::NotFound {
                name: local.to_owned(),
            })?;
        let rendering = if let Some(rendering) = resolved.as_rendering() {
            rendering.clone()
        } else if is_picture(resolved) {
            utul::Rendering {
                name: name.clone(),
                item: utul::ItemRef::new(name.clone()),
                palettes: Vec::new(),
                timescale: utul::Timescale::default_val(),
            }
        } else {
            return Err(DrawError::WrongKind {
                name: local.to_owned(),
                kind: resolved.kind(),
            });
        };

        // The rendering's picture is measured so `draw` knows the length before
        // asking for a tick. `resolve_picture_info` follows the rendering's own
        // `item` through any alias, so a picture of length 0 gives duration 0
        // rather than a per-tick error.
        let info = library
            .resolve_picture_info(rendering.item.name())
            .ok_or_else(|| {
                DrawError::Document(Box::new(utul::DocumentError::UnresolvedReference {
                    item: rendering.name.clone(),
                    reference: rendering.item.clone(),
                }))
            })?;
        Ok(Self {
            library,
            duration: info.duration,
            timescale: rendering.timescale,
            rendering,
        })
    }

    /// How many ticks one turn of the picture takes.
    pub fn duration(&self) -> utul::Ticks {
        self.duration
    }

    /// How many ticks make one second.
    pub fn timescale(&self) -> utul::Timescale {
        self.timescale
    }

    /// Draws the item at `tick`, or `TickPastEnd` when `tick` is at or past
    /// the end of the picture.
    pub fn draw(&self, tick: u32) -> Result<utul::Frame, DrawError> {
        self.library
            .draw(&self.rendering, utul::Ticks::new(tick))
            .map_err(|error| DrawError::Document(Box::new(error)))
    }
}

/// Whether `item` is a picture, which `Library::draw` draws once wrapped in a
/// rendering with no palettes.
///
/// A `tint` counts: utul draws a tint as the picture it holds.
fn is_picture(item: &utul::Item) -> bool {
    item.as_sprite().is_some()
        || item.as_composition().is_some()
        || item.as_effect().is_some()
        || item.as_tilemap().is_some()
        || item.as_timeline().is_some()
        || item.as_tint().is_some()
}
