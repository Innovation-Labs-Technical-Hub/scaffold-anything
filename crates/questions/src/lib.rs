//! The question tree: which question comes next, which options it offers and
//! what the defaults are. The terminal, `--default` and answers files all
//! walk it here, so they cannot disagree.

mod coverage;
mod error;
mod interaction;
mod tree;
mod walk;

pub use coverage::{Coverage, combination_choices};
pub use error::{FlowError, HeldBack};
pub use tree::QuestionTree;
pub use walk::{Answered, Choices, Step};
