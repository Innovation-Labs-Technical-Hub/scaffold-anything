use std::fmt;

use scaffold_merge::MergeError;
use scaffold_questions::FlowError;
use scaffold_tree::{PathError, TreeError};

/// Why answers cannot become a project. Nothing was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComposeError {
    /// The answers do not fit the questions.
    Answers(FlowError),
    /// Two chosen modules refuse each other.
    Conflict {
        /// One module.
        first: String,
        /// The other.
        second: String,
    },
    /// A module is placed per service, and what selects it is not.
    NoService {
        /// The module.
        module: String,
    },
    /// Two files cannot be in one project.
    Tree(TreeError),
    /// A module produces a path some platform cannot store.
    Path {
        /// The module.
        module: String,
        /// Why.
        error: PathError,
    },
    /// The sample identity is left in a file or path.
    Leftover {
        /// The module.
        module: String,
        /// Where and what, one text per trace.
        places: Vec<String>,
    },
    /// Several modules contribute to a file nobody can merge.
    NoMerger {
        /// The file.
        file: String,
        /// The format id.
        format: String,
        /// The modules.
        modules: Vec<String>,
    },
    /// Modules contribute to one file in different formats.
    Formats {
        /// The file.
        file: String,
        /// The modules.
        modules: Vec<String>,
    },
    /// The parts of a shared file do not fit together.
    Merge {
        /// The file.
        file: String,
        /// Why.
        error: MergeError,
    },
}

impl fmt::Display for ComposeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answers(error) => error.fmt(f),
            Self::Conflict { first, second } => {
                write!(f, "`{first}` and `{second}` cannot be in one project")
            }
            Self::NoService { module } => {
                write!(
                    f,
                    "`{module}` is placed per service and was selected without one"
                )
            }
            Self::Tree(error) => error.fmt(f),
            Self::Path { module, error } => write!(f, "`{module}`: {error}"),
            Self::Leftover { module, places } => write!(
                f,
                "`{module}` leaves the sample identity in the project:\n  {}",
                places.join("\n  ")
            ),
            Self::NoMerger {
                file,
                format,
                modules,
            } => write!(
                f,
                "`{file}` is written by `{}`, and `{format}` files cannot be merged",
                modules.join("` and `")
            ),
            Self::Formats { file, modules } => write!(
                f,
                "`{file}` is written in different formats by `{}`",
                modules.join("` and `")
            ),
            Self::Merge { file, error } => write!(f, "`{file}`: {error}"),
        }
    }
}

impl std::error::Error for ComposeError {}

impl From<FlowError> for ComposeError {
    fn from(error: FlowError) -> Self {
        Self::Answers(error)
    }
}

impl From<TreeError> for ComposeError {
    fn from(error: TreeError) -> Self {
        Self::Tree(error)
    }
}
