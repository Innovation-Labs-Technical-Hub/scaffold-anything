use std::collections::BTreeMap;
use std::fmt;

use crate::TreePath;

/// One file of the project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// Its exact content.
    pub bytes: Vec<u8>,
    /// Whether it is a program. Ignored on platforms without that notion.
    pub executable: bool,
    /// The module that wrote it; for a shared file, the first contributor.
    pub owner: String,
}

/// Two files that cannot be in one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeError {
    /// Two modules write the same path.
    Duplicate {
        /// The path.
        path: TreePath,
        /// The module that wrote it first.
        first: String,
        /// The module that wrote it again.
        second: String,
    },
    /// Two paths are one on file systems that ignore case.
    DiffersInCase {
        /// The path that was there first.
        first: String,
        /// The path that clashes with it.
        second: String,
    },
    /// One module writes a file where another needs a directory.
    FileAndDirectory {
        /// The path that is both.
        path: String,
    },
}

impl fmt::Display for TreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate {
                path,
                first,
                second,
            } => write!(
                f,
                "`{path}` is written by both `{first}` and `{second}` and is not declared as shared"
            ),
            Self::DiffersInCase { first, second } => write!(
                f,
                "`{first}` and `{second}` differ only in upper and lower case"
            ),
            Self::FileAndDirectory { path } => {
                write!(
                    f,
                    "`{path}` is a file for one module and a directory for another"
                )
            }
        }
    }
}

impl std::error::Error for TreeError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    File,
    Directory,
}

/// All files of a project, ordered by path.
#[derive(Debug, Clone, Default)]
pub struct Tree {
    files: BTreeMap<TreePath, File>,
    /// Every file and directory by its lowercase spelling.
    names: BTreeMap<String, (String, Kind)>,
}

impl Tree {
    /// Adds a file.
    ///
    /// # Errors
    ///
    /// Refuses a path that is taken, that differs from another only in case,
    /// or that is a directory of another file.
    pub fn insert(&mut self, path: TreePath, file: File) -> Result<(), TreeError> {
        if let Some(present) = self.files.get(&path) {
            return Err(TreeError::Duplicate {
                path,
                first: present.owner.clone(),
                second: file.owner,
            });
        }
        let directories = path.directories().map(|d| (d, Kind::Directory));
        for (name, kind) in directories.chain([(path.as_str(), Kind::File)]) {
            match self.names.get(&name.to_ascii_lowercase()) {
                Some((present, _)) if present != name => {
                    return Err(TreeError::DiffersInCase {
                        first: present.clone(),
                        second: name.to_owned(),
                    });
                }
                Some((_, present)) if *present != kind || kind == Kind::File => {
                    return Err(TreeError::FileAndDirectory {
                        path: name.to_owned(),
                    });
                }
                _ => {}
            }
        }
        for directory in path.directories() {
            self.names.insert(
                directory.to_ascii_lowercase(),
                (directory.to_owned(), Kind::Directory),
            );
        }
        self.names.insert(
            path.as_str().to_ascii_lowercase(),
            (path.as_str().to_owned(), Kind::File),
        );
        self.files.insert(path, file);
        Ok(())
    }

    /// Gives a file that is already there another content.
    pub fn replace(&mut self, path: &str, bytes: Vec<u8>) {
        let file = self.files.iter_mut().find(|(p, _)| p.as_str() == path);
        if let Some((_, file)) = file {
            file.bytes = bytes;
        }
    }

    /// Whether there is a file at `path`.
    #[must_use]
    pub fn has(&self, path: &str) -> bool {
        self.files.keys().any(|present| present.as_str() == path)
    }

    /// The file at `path`.
    #[must_use]
    pub fn get(&self, path: &TreePath) -> Option<&File> {
        self.files.get(path)
    }

    /// Every file, ordered by path.
    pub fn iter(&self) -> impl Iterator<Item = (&TreePath, &File)> {
        self.files.iter()
    }

    /// The number of files.
    #[must_use]
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// Whether the tree has no file.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(owner: &str) -> File {
        File {
            bytes: Vec::new(),
            executable: false,
            owner: owner.to_owned(),
        }
    }

    fn path(text: &str) -> TreePath {
        TreePath::new(text).expect("valid path")
    }

    #[test]
    fn names_both_modules_that_write_one_path() {
        let mut tree = Tree::default();
        tree.insert(path("a/b"), file("one")).expect("free");
        assert_eq!(
            tree.insert(path("a/b"), file("two"))
                .expect_err("taken")
                .to_string(),
            "`a/b` is written by both `one` and `two` and is not declared as shared"
        );
    }

    /// Scenario: composition: Paths that differ only in case
    #[test]
    fn paths_that_differ_only_in_case_are_refused_and_both_named() {
        let mut tree = Tree::default();
        tree.insert(path("Docs/a.md"), file("one")).expect("free");
        assert_eq!(
            tree.insert(path("docs/b.md"), file("two"))
                .expect_err("one directory on Windows and macOS")
                .to_string(),
            "`Docs` and `docs` differ only in upper and lower case"
        );
    }

    #[test]
    fn a_path_cannot_be_a_file_and_a_directory() {
        let mut tree = Tree::default();
        tree.insert(path("a"), file("one")).expect("free");
        assert!(tree.insert(path("a/b"), file("two")).is_err());
        tree.insert(path("c/d"), file("one")).expect("free");
        assert!(tree.insert(path("c"), file("two")).is_err());
        assert_eq!(tree.len(), 2);
    }
}
