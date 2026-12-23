use crate::wrap;

/// How a line stands out. Nothing is said by looks alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// A question.
    Question,
    /// The highlighted option.
    Active,
    /// Ordinary text.
    Plain,
    /// Reasons and hints.
    Quiet,
    /// Why an answer cannot be used.
    Problem,
}

/// One line on the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its text, never wider than the frame was made for.
    pub text: String,
    /// How it stands out.
    pub look: Look,
}

/// The lines of a question.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Frame {
    /// The lines, from the top.
    pub rows: Vec<Row>,
    /// Row and column of the text cursor, when text is typed.
    pub cursor: Option<(usize, usize)>,
}

impl Frame {
    /// Adds a text, broken between words. The first line starts with `mark`,
    /// the others are indented as far.
    pub(crate) fn text(&mut self, mark: &str, text: &str, look: Look, columns: usize) {
        let indent = wrap::width(mark);
        let lines = wrap::words(text, columns.saturating_sub(indent).max(1));
        for (index, line) in lines.into_iter().enumerate() {
            let start = if index == 0 {
                mark.to_owned()
            } else {
                " ".repeat(indent)
            };
            self.rows.push(Row {
                text: format!("{start}{line}"),
                look,
            });
        }
    }
}
