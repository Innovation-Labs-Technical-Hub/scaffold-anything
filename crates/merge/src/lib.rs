//! Merges files that several modules contribute to, by structure.
//!
//! Rules for every format:
//! - fragments are merged in the order given; the first one is the start;
//! - maps merge key by key, and keys keep the order they first appeared in;
//! - lists are unions in first-seen order;
//! - one value set differently by two modules is a conflict that names the
//!   key and both modules.

mod compose_include;
mod json;
mod lines;
mod markdown;
mod owners;
mod toml;

use std::fmt;

/// A format with a merger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// JSON without comments, such as `package.json`.
    Json,
    /// TOML, such as `Cargo.toml` and `mise.toml`. Comments are kept.
    Toml,
    /// Markdown merged by its level-two headings.
    MarkdownSections,
    /// Files of independent lines, such as `.gitignore`.
    Lines,
    /// The root Compose file, which holds only a name and a list of includes.
    ComposeInclude,
}

const FORMATS: &[(&str, Format)] = &[
    ("json", Format::Json),
    ("toml", Format::Toml),
    ("markdown-sections", Format::MarkdownSections),
    ("lines", Format::Lines),
    ("compose-include", Format::ComposeInclude),
];

impl Format {
    /// The format with this id, or `None` when there is no merger for it.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        FORMATS
            .iter()
            .find(|(known, _)| *known == id)
            .map(|(_, format)| *format)
    }

    /// Whether two modules can disagree in this format, beyond adding text.
    #[must_use]
    pub fn holds_values(self) -> bool {
        matches!(self, Self::Json | Self::Toml)
    }
}

/// One module's contribution to a shared file.
#[derive(Debug, Clone, Copy)]
pub struct Fragment<'a> {
    /// The module, named in conflicts.
    pub module: &'a str,
    /// The contribution, a valid file of its format.
    pub text: &'a str,
}

/// Why fragments could not be merged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeError {
    /// Two modules set one value differently.
    Conflict {
        /// The key, as a path of names separated by `/`.
        key: String,
        /// The module that set it first.
        first: String,
        /// The module that disagrees.
        second: String,
    },
    /// A fragment is not a valid file of its format.
    Invalid {
        /// The module it belongs to.
        module: String,
        /// What is wrong.
        reason: String,
    },
}

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflict { key, first, second } => {
                write!(f, "`{key}` is set differently by `{first}` and `{second}`")
            }
            Self::Invalid { module, reason } => {
                write!(f, "the contribution of `{module}` is not valid: {reason}")
            }
        }
    }
}

impl std::error::Error for MergeError {}

/// Merges `fragments` in the order given.
///
/// # Errors
///
/// Fails when a fragment is not valid in its format or two modules set one
/// value differently.
pub fn merge(format: Format, fragments: &[Fragment<'_>]) -> Result<String, MergeError> {
    match format {
        Format::Json => json::merge(fragments),
        Format::Toml => toml::merge(fragments),
        Format::MarkdownSections => markdown::merge(fragments),
        Format::Lines => Ok(lines::merge(fragments)),
        Format::ComposeInclude => compose_include::merge(fragments),
    }
}

fn invalid(module: &str, reason: impl fmt::Display) -> MergeError {
    MergeError::Invalid {
        module: module.to_owned(),
        reason: reason.to_string().trim().to_owned(),
    }
}
