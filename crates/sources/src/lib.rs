//! The catalog and the modules: embedded in the binary, or read from a
//! directory by repository tasks and tests.

mod walk;

use std::fs;
use std::io;
use std::path::Path;

use scaffold_manifest::SourceFile;

include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

/// The sources this binary was built with. Nothing else is ever read or
/// downloaded to generate a project.
#[must_use]
pub fn embedded() -> Vec<SourceFile> {
    EMBEDDED
        .iter()
        .map(|(path, bytes)| SourceFile {
            path: (*path).to_owned(),
            bytes: bytes.to_vec(),
        })
        .collect()
}

/// Reads sources from a directory that holds `catalog/` and `modules/`.
///
/// # Errors
///
/// Fails when a file cannot be read or is not a plain file.
pub fn read(root: &Path) -> io::Result<Vec<SourceFile>> {
    walk::files(root)?
        .into_iter()
        .map(|(path, file)| {
            Ok(SourceFile {
                path,
                bytes: fs::read(file)?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_sources_are_the_ones_in_the_repository() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(embedded(), read(&root).expect("readable"));
    }
}
