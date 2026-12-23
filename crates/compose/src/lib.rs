//! Turns answers into one file tree: which modules, in which order, at which
//! place, with shared files merged. Pure: it reads and writes nothing.

mod composer;
mod documents;
mod engine;
mod error;
mod layout;
mod locks;
mod placement;
mod sharing;

pub use engine::Engine;
pub use error::ComposeError;
pub use layout::library_root;
pub use placement::Placed;
