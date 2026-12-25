//! The file tree every step of the engine passes on.
//!
//! A [`Tree`] holds the whole project in memory: relative paths, contents,
//! whether a file is executable, and which module owns it. A path can enter
//! a tree only when it is valid on Linux, macOS and Windows and stays inside
//! the project, so no later step has to ask.

mod name;
mod path;
mod tree;
mod written;

pub use name::{NameProblem, check_name};
pub use path::{PathError, TreePath};
pub use tree::{File, Tree, TreeError};
pub use written::{without_verbatim, written};
