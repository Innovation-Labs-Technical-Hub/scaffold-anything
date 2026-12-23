//! The answers a project is generated from.
//!
//! [`Given`] is what a person or a file said, possibly incomplete.
//! [`Answers`] is complete: every question that applies has its answer, so
//! generation needs nothing else.

mod answers;
mod given;
mod letters;
mod names;

pub use answers::{Answers, Generator, Project};
pub use given::{Given, GivenError, SCHEMA};
pub use names::{NameError, Slug, check_line};

/// The answer to one question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    /// One option.
    One(String),
    /// Any number of options or names.
    Many(Vec<String>),
}

impl Choice {
    /// The values chosen.
    #[must_use]
    pub fn values(&self) -> &[String] {
        match self {
            Self::One(value) => std::slice::from_ref(value),
            Self::Many(values) => values,
        }
    }
}
