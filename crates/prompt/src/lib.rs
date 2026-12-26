//! Questions in a terminal.
//!
//! Each question is a small state machine: it takes keys and says which lines
//! it looks like at a given width and height. [`Terminal`] reads the keys and
//! draws the lines. Marks are plain characters, so nothing depends on color.
//!
//! The crate knows nothing about projects, and has no text of its own: what
//! the user reads comes from the caller.

mod choose;
mod frame;
mod terminal;
mod typed;
mod watch;
mod wrap;

pub use choose::{Choose, Item};
pub use frame::{Frame, Look, Row};
pub use terminal::Terminal;
pub use typed::Typed;

/// Texts around every question.
#[derive(Debug, Clone)]
pub struct Hints {
    /// Under a list of which one is chosen.
    pub one: String,
    /// Under a list of which several are chosen.
    pub several: String,
    /// Under a text to type.
    pub typed: String,
    /// Added when the question before can be shown again.
    pub back: String,
    /// Marks the option taken when the user only presses Enter.
    pub default: String,
}

/// How a question ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply<T> {
    /// With an answer.
    Answer(T),
    /// The user wants the question before.
    Back,
    /// The user ends everything.
    Stop,
}

/// What a key did to a question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step<T> {
    /// It is still open.
    Open,
    /// It ended.
    Done(Reply<T>),
}

/// A question that a terminal can show.
pub trait Prompt {
    /// The answer.
    type Answer;

    /// Takes one key.
    fn key(&mut self, key: crossterm::event::KeyEvent) -> Step<Self::Answer>;

    /// Takes pasted text.
    fn paste(&mut self, _text: &str) {}

    /// The question as it looks now, for a terminal of this size.
    fn frame(&self, hints: &Hints, width: usize, height: usize) -> Frame;

    /// The question and its answer, to be left on the screen.
    fn summary(&self, answer: &Self::Answer) -> (String, String);
}
