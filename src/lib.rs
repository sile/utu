//! The `utu` crate: an editor and tools for `utul` documents.
//!
//! The crate is built up again around [`utul`] 0.1. The modules are private
//! to the crate and their public items are re-exported here; the sile-rust
//! flat layout keeps every module in a file directly under `src/`.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

mod document;
mod edit_action;
mod edit_render;
mod edit_state;
mod frame;
mod load;
mod png;
mod terminal;

pub use document::format;
pub use edit_action::{
    EditAction, EditReport, NeutralAction, TransformAction, action_for_input, apply_action,
    apply_click, transform_action_for_input,
};
pub use edit_render::EditScreen;
pub use edit_state::{EditState, EditStateError, Mode, PickOutcome, Tool};
pub use frame::{DrawError, DrawableItem};
pub use load::{LoadError, load};
pub use png::{PngError, encode as encode_png};
pub use terminal::{TerminalCellStyle, to_terminal_frame};
