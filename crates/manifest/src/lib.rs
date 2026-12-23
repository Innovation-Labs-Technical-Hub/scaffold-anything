//! What a module is: its manifest, its files, and the rules both must keep.

mod library;
mod manifest;
mod module;
mod problem;
mod validate;

pub use library::{Library, SourceFile};
pub use manifest::{Contribution, Kind, Lock, Manifest};
pub use module::{Content, Module, SharedFile};
pub use problem::Problem;
