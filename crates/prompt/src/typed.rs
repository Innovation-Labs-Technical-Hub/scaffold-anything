use std::fmt;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::choose::with_back;
use crate::frame::{Look, Row};
use crate::{Frame, Hints, Prompt, Reply, Step, wrap};

/// Says why a text cannot be the answer.
type Check<'a> = Box<dyn Fn(&str) -> Result<(), String> + 'a>;

/// A question answered by typing.
pub struct Typed<'a> {
    question: String,
    note: String,
    text: Vec<char>,
    cursor: usize,
    /// Whether the text is still the suggestion. Typing then replaces it.
    is_suggestion: bool,
    check: Check<'a>,
    problem: Option<String>,
    has_back: bool,
}

impl fmt::Debug for Typed<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Typed")
            .field("question", &self.question)
            .field("text", &self.text)
            .finish_non_exhaustive()
    }
}

impl<'a> Typed<'a> {
    /// A question with a suggested answer, which may be empty.
    #[must_use]
    pub fn new(
        question: &str,
        suggestion: &str,
        check: impl Fn(&str) -> Result<(), String> + 'a,
    ) -> Self {
        let text: Vec<char> = suggestion.chars().collect();
        Self {
            question: question.to_owned(),
            note: String::new(),
            cursor: text.len(),
            text,
            is_suggestion: true,
            check: Box::new(check),
            problem: None,
            has_back: false,
        }
    }

    /// Adds a line under the question.
    #[must_use]
    pub fn with_note(mut self, note: &str) -> Self {
        note.clone_into(&mut self.note);
        self
    }

    /// Whether the user can go back from here.
    #[must_use]
    pub fn with_back(mut self, has_back: bool) -> Self {
        self.has_back = has_back;
        self
    }

    fn insert(&mut self, c: char) {
        if self.is_suggestion {
            self.clear();
        }
        self.text.insert(self.cursor, c);
        self.cursor += 1;
        self.edited();
    }

    fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.edited();
    }

    fn edited(&mut self) {
        self.is_suggestion = false;
        self.problem = None;
    }

    fn submit(&mut self) -> Step<String> {
        let text: String = self.text.iter().collect();
        let text = text.trim().to_owned();
        match (self.check)(&text) {
            Ok(()) => Step::Done(Reply::Answer(text)),
            Err(problem) => {
                self.problem = Some(problem);
                self.is_suggestion = false;
                Step::Open
            }
        }
    }
}

impl Prompt for Typed<'_> {
    type Answer = String;

    fn key(&mut self, key: KeyEvent) -> Step<String> {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Enter => return self.submit(),
            KeyCode::Char('u') if control => self.clear(),
            KeyCode::Char('a') if control => self.cursor = 0,
            KeyCode::Char('e') if control => self.cursor = self.text.len(),
            KeyCode::Char(c) if !control => self.insert(c),
            KeyCode::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.text.remove(self.cursor);
                self.edited();
            }
            KeyCode::Delete if self.cursor < self.text.len() => {
                self.text.remove(self.cursor);
                self.edited();
            }
            KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
                self.is_suggestion = false;
            }
            KeyCode::Right => {
                self.cursor = (self.cursor + 1).min(self.text.len());
                self.is_suggestion = false;
            }
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.text.len(),
            _ => {}
        }
        Step::Open
    }

    fn paste(&mut self, text: &str) {
        for c in text.chars().filter(|c| !c.is_control()) {
            self.insert(c);
        }
    }

    fn frame(&self, hints: &Hints, columns: usize, height: usize) -> Frame {
        const MARK: &str = "> ";
        let room = columns.saturating_sub(MARK.len()).max(1);
        let mut frame = Frame::default();
        frame.text("", &self.question, Look::Question, columns);
        if !self.note.is_empty() {
            frame.text("", &self.note, Look::Quiet, columns);
        }
        let text: String = self.text.iter().collect();
        let text = if self.is_suggestion && !text.is_empty() {
            format!("{text} {}", hints.default)
        } else {
            text
        };
        let before: String = self.text[..self.cursor].iter().collect();
        let mut lines = wrap::characters(&text, room);
        let mut above = wrap::characters(&before, room);
        let mut column = above.last().map_or(0, |line| wrap::width(line));
        if column >= room {
            // The cursor stands behind the last column, on a line of its own.
            above.push(String::new());
            column = 0;
        }
        while lines.len() < above.len() {
            lines.push(String::new());
        }
        frame.cursor = Some((frame.rows.len() + above.len() - 1, MARK.len() + column));
        for (index, line) in lines.into_iter().enumerate() {
            let start = if index == 0 { MARK } else { "  " };
            frame.rows.push(Row {
                text: format!("{start}{line}"),
                look: Look::Active,
            });
        }
        if let Some(problem) = &self.problem {
            frame.text("! ", problem, Look::Problem, columns);
        }
        let mut end = Frame::default();
        end.text(
            "",
            &with_back(&hints.typed, hints, self.has_back),
            Look::Quiet,
            columns,
        );
        if frame.rows.len() + end.rows.len() <= height {
            frame.rows.append(&mut end.rows);
        }
        frame
    }

    fn summary(&self, answer: &String) -> (String, String) {
        (self.question.clone(), answer.clone())
    }
}
