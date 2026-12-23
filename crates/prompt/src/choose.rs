use crossterm::event::{KeyCode, KeyEvent};

use crate::frame::Look;
use crate::{Frame, Hints, Prompt, Reply, Step};

/// One option of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// What it is.
    pub label: String,
    /// Why one would take it. Shown while it is highlighted.
    pub reason: String,
}

/// A list from which one item is chosen, or several.
#[derive(Debug, Clone)]
pub struct Choose {
    question: String,
    items: Vec<Item>,
    /// The items that are checked; `None` when exactly one is chosen.
    checked: Option<Vec<bool>>,
    default: Option<usize>,
    active: usize,
    typed: String,
    has_back: bool,
}

impl Choose {
    /// A list to choose one item from. `active` is highlighted first,
    /// `default` is marked as such.
    #[must_use]
    pub fn one(question: &str, items: Vec<Item>, active: usize, default: Option<usize>) -> Self {
        Self {
            question: question.to_owned(),
            active: active.min(items.len().saturating_sub(1)),
            items,
            checked: None,
            default,
            typed: String::new(),
            has_back: false,
        }
    }

    /// A list to choose any number of items from.
    #[must_use]
    pub fn several(question: &str, items: Vec<Item>, checked: Vec<bool>) -> Self {
        let mut list = Self::one(question, items, 0, None);
        let mut checked = checked;
        checked.resize(list.items.len(), false);
        list.checked = Some(checked);
        list
    }

    /// Whether the user can go back from here.
    #[must_use]
    pub fn with_back(mut self, has_back: bool) -> Self {
        self.has_back = has_back;
        self
    }

    fn answer(&self) -> Vec<usize> {
        match &self.checked {
            None => vec![self.active],
            Some(checked) => (0..self.items.len()).filter(|i| checked[*i]).collect(),
        }
    }

    /// Highlights the first item that starts with what was typed, or else the
    /// first with a word that does.
    fn search(&mut self) {
        let typed = self.typed.to_lowercase();
        let labels: Vec<String> = self.items.iter().map(|i| i.label.to_lowercase()).collect();
        let found = labels
            .iter()
            .position(|label| label.starts_with(&typed))
            .or_else(|| {
                labels
                    .iter()
                    .position(|label| label.split_whitespace().any(|w| w.starts_with(&typed)))
            });
        match found {
            Some(index) => self.active = index,
            // Nothing matches any more: start again with the last letter.
            None if self.typed.chars().count() > 1 => {
                self.typed = self.typed.chars().last().into_iter().collect();
                self.search();
            }
            None => self.typed.clear(),
        }
    }

    fn move_to(&mut self, index: usize) {
        self.active = index.min(self.items.len().saturating_sub(1));
        self.typed.clear();
    }

    fn mark(&self, index: usize) -> String {
        let pointer = if index == self.active { "> " } else { "  " };
        let check = match &self.checked {
            None => "",
            Some(checked) if checked[index] => "[x] ",
            Some(_) => "[ ] ",
        };
        format!("{pointer}{check}")
    }

    /// The rows of one item.
    fn item(&self, index: usize, hints: &Hints, columns: usize) -> Frame {
        let mut rows = Frame::default();
        let item = &self.items[index];
        let is_active = index == self.active;
        let look = if is_active { Look::Active } else { Look::Plain };
        let label = if self.default == Some(index) {
            format!("{} {}", item.label, hints.default)
        } else {
            item.label.clone()
        };
        rows.text(&self.mark(index), &label, look, columns);
        if is_active && !item.reason.is_empty() {
            rows.text("    ", &item.reason, Look::Quiet, columns);
        }
        rows
    }
}

impl Prompt for Choose {
    type Answer = Vec<usize>;

    fn key(&mut self, key: KeyEvent) -> Step<Vec<usize>> {
        let last = self.items.len().saturating_sub(1);
        match key.code {
            KeyCode::Enter => return Step::Done(Reply::Answer(self.answer())),
            KeyCode::Up if self.active == 0 => self.move_to(last),
            KeyCode::Up => self.move_to(self.active - 1),
            KeyCode::Down | KeyCode::Tab if self.active == last => self.move_to(0),
            KeyCode::Down | KeyCode::Tab => self.move_to(self.active + 1),
            KeyCode::Home => self.move_to(0),
            KeyCode::End => self.move_to(last),
            KeyCode::Backspace => {
                self.typed.pop();
                if !self.typed.is_empty() {
                    self.search();
                }
            }
            KeyCode::Char(' ') if self.checked.is_some() => {
                if let Some(checked) = &mut self.checked
                    && let Some(checked) = checked.get_mut(self.active)
                {
                    *checked = !*checked;
                }
                self.typed.clear();
            }
            KeyCode::Char(c) => {
                self.typed.push(c);
                self.search();
            }
            _ => {}
        }
        Step::Open
    }

    fn frame(&self, hints: &Hints, columns: usize, height: usize) -> Frame {
        let mut frame = Frame::default();
        frame.text("", &self.question, Look::Question, columns);
        let mut end = Frame::default();
        let hint = if self.checked.is_some() {
            &hints.several
        } else {
            &hints.one
        };
        end.text(
            "",
            &with_back(hint, hints, self.has_back),
            Look::Quiet,
            columns,
        );

        // The highlighted item is always there; its neighbours as far as they
        // fit. The hint gives way when the screen is very low.
        let mut room = height.saturating_sub(frame.rows.len());
        if self.items.is_empty() {
            frame.rows.append(&mut end.rows);
            return frame;
        }
        let active = self.item(self.active, hints, columns).rows;
        if room > active.len() + end.rows.len() {
            room -= end.rows.len();
        } else {
            end.rows.clear();
        }
        room = room.saturating_sub(active.len());
        let mut above: Vec<Vec<_>> = Vec::new();
        let mut below: Vec<Vec<_>> = Vec::new();
        let (mut up, mut down) = (self.active, self.active + 1);
        loop {
            let before = room;
            if down < self.items.len() {
                let rows = self.item(down, hints, columns).rows;
                if rows.len() <= room {
                    room -= rows.len();
                    below.push(rows);
                    down += 1;
                }
            }
            if up > 0 {
                let rows = self.item(up - 1, hints, columns).rows;
                if rows.len() <= room {
                    room -= rows.len();
                    above.push(rows);
                    up -= 1;
                }
            }
            if room == before {
                break;
            }
        }
        frame.rows.extend(above.into_iter().rev().flatten());
        frame.rows.extend(active);
        frame.rows.extend(below.into_iter().flatten());
        frame.rows.append(&mut end.rows);
        frame
    }

    fn summary(&self, answer: &Vec<usize>) -> (String, String) {
        let labels: Vec<&str> = answer
            .iter()
            .map(|i| self.items[*i].label.as_str())
            .collect();
        let labels = if labels.is_empty() {
            "-".to_owned()
        } else {
            labels.join(", ")
        };
        (self.question.clone(), labels)
    }
}

pub(crate) fn with_back(hint: &str, hints: &Hints, has_back: bool) -> String {
    if has_back {
        format!("{hint} {}", hints.back)
    } else {
        hint.to_owned()
    }
}
