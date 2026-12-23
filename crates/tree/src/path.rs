use std::fmt;
use std::path::{Path, PathBuf};

use crate::{NameProblem, check_name};

/// Windows tools stop at 260 characters for the whole path. This leaves room
/// for the directory the project is in.
const MAX_CHARS: usize = 180;

/// A path relative to the project, with `/` between its names.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TreePath(String);

/// Why a path cannot be part of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathError {
    /// One of its names cannot be stored on every platform.
    Name {
        /// The whole path.
        path: String,
        /// The reason.
        problem: NameProblem,
    },
    /// The path has characters outside ASCII, which platforms store differently.
    NotAscii {
        /// The whole path.
        path: String,
    },
    /// The path leads into a Git directory.
    GitDirectory {
        /// The whole path.
        path: String,
    },
    /// The path is too long for Windows tools.
    TooLong {
        /// The whole path.
        path: String,
    },
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name { path, problem } => {
                write!(
                    f,
                    "`{}` is not a portable path: {problem}",
                    path.escape_debug()
                )
            }
            Self::NotAscii { path } => write!(
                f,
                "`{}` is not a portable path: it has characters that platforms store differently",
                path.escape_debug()
            ),
            Self::GitDirectory { path } => {
                write!(f, "`{path}` leads into a `.git` directory")
            }
            Self::TooLong { path } => {
                write!(f, "`{path}` is longer than {MAX_CHARS} characters")
            }
        }
    }
}

impl std::error::Error for PathError {}

impl TreePath {
    /// Checks and takes a relative path written with `/`.
    ///
    /// # Errors
    ///
    /// Refuses absolute paths, steps outside the project, names some platform
    /// cannot store, and anything inside `.git`.
    pub fn new(path: &str) -> Result<Self, PathError> {
        let owned = || path.to_owned();
        for name in path.split('/') {
            check_name(name).map_err(|problem| PathError::Name {
                path: owned(),
                problem,
            })?;
            if name.eq_ignore_ascii_case(".git") || name.eq_ignore_ascii_case("git~1") {
                return Err(PathError::GitDirectory { path: owned() });
            }
        }
        if !path.is_ascii() {
            return Err(PathError::NotAscii { path: owned() });
        }
        if path.len() > MAX_CHARS {
            return Err(PathError::TooLong { path: owned() });
        }
        Ok(Self(owned()))
    }

    /// The path as text, with `/` between names.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The last name of the path.
    #[must_use]
    pub fn file_name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or(&self.0)
    }

    /// Every directory above the path, outermost first.
    pub fn directories(&self) -> impl Iterator<Item = &str> {
        self.0.match_indices('/').map(|(end, _)| &self.0[..end])
    }

    /// The path below `root`, in the notation of this platform.
    #[must_use]
    pub fn under(&self, root: &Path) -> PathBuf {
        let mut full = root.to_path_buf();
        full.extend(self.0.split('/'));
        full
    }
}

impl fmt::Display for TreePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_every_way_out_of_the_project() {
        for path in [
            "../x",
            "a/../../x",
            "/etc/passwd",
            "a//b",
            "a/",
            "",
            "C:/x",
            "a\\..\\b",
            "./a",
        ] {
            assert!(
                matches!(TreePath::new(path), Err(PathError::Name { .. })),
                "{path}"
            );
        }
    }

    #[test]
    fn refuses_the_git_directory_in_any_spelling() {
        for path in [".git/hooks/pre-commit", "a/.GIT/config", "git~1/config"] {
            assert!(
                matches!(TreePath::new(path), Err(PathError::GitDirectory { .. })),
                "{path}"
            );
        }
        assert!(TreePath::new(".gitignore").is_ok());
        assert!(TreePath::new(".github/workflows/ci.yml").is_ok());
    }

    /// Scenario: composition: Path not valid on Windows
    #[test]
    fn a_path_windows_cannot_store_is_refused_with_its_reason() {
        let error = TreePath::new("services/aux/README.md").expect_err("aux is a device");
        assert_eq!(
            error.to_string(),
            "`services/aux/README.md` is not a portable path: Windows reserves this name"
        );
    }

    #[test]
    fn refuses_names_that_platforms_normalise_differently() {
        assert!(matches!(
            TreePath::new("docs/đơn.md"),
            Err(PathError::NotAscii { .. })
        ));
    }

    #[test]
    fn lists_the_directories_above_a_file() {
        let path = TreePath::new("a/b/c.md").expect("valid");
        assert_eq!(path.directories().collect::<Vec<_>>(), ["a", "a/b"]);
        assert_eq!(path.file_name(), "c.md");
    }
}
