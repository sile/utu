//! The `utu` crate: an editor and tools for `utul` documents.
//!
//! The crate is built up again around [`utul`] 0.1. The modules are private
//! to the crate and their public items are re-exported here; the sile-rust
//! flat layout keeps every module in a file directly under `src/`.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

mod load;

pub use load::{LoadError, load};
