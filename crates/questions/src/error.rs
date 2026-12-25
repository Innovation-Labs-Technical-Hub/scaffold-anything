use std::fmt;

use scaffold_answers::NameError;

/// A chosen option that is not offered yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldBack {
    /// The key.
    pub key: String,
    /// The value given.
    pub value: String,
    /// Why, as the catalog records it.
    pub reason: String,
}

/// Why answers do not fit the questions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowError {
    /// No question has this key.
    UnknownKey {
        /// The key.
        key: String,
        /// The known key that looks most like it.
        closest: Option<String>,
    },
    /// The other answers make this question irrelevant.
    NotAsked {
        /// The key.
        key: String,
    },
    /// The answers hold options that are not offered yet.
    HeldBack(Vec<HeldBack>),
    /// The option is not offered together with the other answers.
    NotOffered {
        /// The key.
        key: String,
        /// The value given.
        value: String,
        /// The values that are offered.
        allowed: Vec<String>,
    },
    /// The option is of no use without another one.
    Needs {
        /// The key.
        key: String,
        /// The value given.
        value: String,
        /// The value it needs next to it.
        needed: String,
    },
    /// A list where one value belongs, or the other way round.
    WrongShape {
        /// The key.
        key: String,
        /// Whether a list belongs here.
        list: bool,
    },
    /// A name cannot be used.
    Name {
        /// The key.
        key: String,
        /// The name.
        value: String,
        /// Why.
        problem: NameError,
    },
}

impl fmt::Display for FlowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownKey { key, closest } => {
                write!(f, "`{key}` is not a known key")?;
                match closest {
                    Some(closest) => write!(f, "; did you mean `{closest}`?"),
                    None => Ok(()),
                }
            }
            Self::HeldBack(held) => {
                write!(f, "leave out of the answers what is not offered yet:")?;
                for HeldBack { key, value, reason } in held {
                    write!(f, "\n  - `{key}`: `{value}`. {reason}")?;
                }
                Ok(())
            }
            Self::NotAsked { key } => write!(
                f,
                "`{key}` does not apply with the other answers; remove it"
            ),
            Self::NotOffered {
                key,
                value,
                allowed,
            } if allowed.is_empty() => write!(
                f,
                "`{key}`: `{value}` is not offered; this version has no tested option here yet"
            ),
            Self::NotOffered {
                key,
                value,
                allowed,
            } => write!(
                f,
                "`{key}`: `{value}` is not offered with the other answers; choose from: {}",
                allowed.join(", ")
            ),
            Self::Needs { key, value, needed } => {
                write!(
                    f,
                    "`{key}`: `{value}` needs `{needed}`; add it, or leave `{value}` out"
                )
            }
            Self::WrongShape { key, list: true } => write!(f, "`{key}` must be a list"),
            Self::WrongShape { key, list: false } => write!(f, "`{key}` must be one text"),
            Self::Name {
                key,
                value,
                problem,
            } => write!(f, "`{key}`: `{value}` cannot be used: {problem}"),
        }
    }
}

impl std::error::Error for FlowError {}
