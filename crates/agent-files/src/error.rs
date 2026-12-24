use std::fmt;
use std::io;
use std::path::PathBuf;

use crate::shown::shown;

/// A failure that stops checking or syncing: the files could not be read or
/// written. Problems with their content are reported as [`crate::Finding`]s.
#[derive(Debug)]
pub enum Error {
    /// Reading or writing a path failed.
    Io {
        /// The path that was being read or written.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },
    /// Sync refused to write because the source is invalid.
    InvalidSource {
        /// What is wrong with the source, one entry per problem.
        findings: Vec<crate::Finding>,
    },
}

impl Error {
    pub(crate) fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", shown(path)),
            Self::InvalidSource { findings } => {
                write!(f, "nothing was written: the agent files have problems")?;
                for finding in findings {
                    write!(f, "\n  - {finding}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::InvalidSource { .. } => None,
        }
    }
}
