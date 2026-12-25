//! How a report writes a path.

use std::path::{Component, Path, PathBuf};

use scaffold_tree::written;

/// The path as a report writes it, with one kind of separator. A path inside the project is written
/// with `/` on every platform, as the project's own files and records write it.
/// A path that starts with a drive, a share or a separator is written the way
/// this platform writes it, and on Windows without `\\?\`.
#[must_use]
pub fn shown(path: &Path) -> String {
    // Windows calls `\a` and `C:a` relative; joined with `/` they would say
    // something else.
    let is_anchored =
        path.has_root() || matches!(path.components().next(), Some(Component::Prefix(_)));
    if !is_anchored {
        let names: Vec<_> = path.iter().map(|name| name.to_string_lossy()).collect();
        return names.join("/");
    }
    let own: PathBuf = path.components().collect();
    let own = written(&own);
    // A share or a prefix keeps the separators it was typed with.
    if cfg!(windows) {
        own.replace('/', "\\")
    } else {
        own
    }
}
