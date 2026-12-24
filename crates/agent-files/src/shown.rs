//! How a report writes a path.

use std::path::{Path, PathBuf};

/// The path with one kind of separator. A path inside the project is written
/// with `/` on every platform, as the project's own files and records write it;
/// a full path is written the way this platform writes it.
pub(crate) fn shown(path: &Path) -> String {
    if path.is_relative() {
        let names: Vec<_> = path.iter().map(|name| name.to_string_lossy()).collect();
        names.join("/")
    } else {
        let own: PathBuf = path.components().collect();
        own.display().to_string()
    }
}
