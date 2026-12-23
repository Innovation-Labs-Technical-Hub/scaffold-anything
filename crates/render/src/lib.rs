//! Module files are real projects written with a sample identity. This crate
//! rewrites them to the user's identity and proves that nothing of the
//! sample is left.
//!
//! All spellings are matched in one pass over the source, longest first. A
//! value the user gave is therefore never rewritten itself and never
//! mistaken for a leftover, even when it contains the sample.

mod identity;
mod prose;

pub use identity::{Identity, Leftover};
