use std::io::{self, IsTerminal as _, Stderr, Write as _};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Color, ResetColor, SetAttribute, SetForegroundColor};
use crossterm::terminal::{Clear, ClearType};
use crossterm::{cursor, queue, terminal};

use crate::frame::{Frame, Look, Row};
use crate::{Hints, Prompt, Reply, Step, watch, wrap};

/// How long a request to stop can go unnoticed.
pub(crate) const PATIENCE: Duration = Duration::from_millis(100);
/// The size assumed when the terminal does not tell.
const SIZE: (u16, u16) = (80, 24);

/// The terminal while questions are asked. Drawing happens on the error
/// output, so that the standard output can be redirected.
pub struct Terminal<'a> {
    out: Stderr,
    has_color: bool,
    hints: Hints,
    stop: &'a (dyn Fn() -> bool + Sync),
    abandon: fn() -> !,
    /// The questions that were answered, as they were left on the screen.
    answered: Vec<String>,
}

impl std::fmt::Debug for Terminal<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Terminal").finish_non_exhaustive()
    }
}

/// Gives the terminal back in its normal mode, however asking ended.
struct RawMode;

impl RawMode {
    fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let guard = Self;
        queue!(io::stderr(), event::EnableBracketedPaste)?;
        Ok(guard)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        give_back();
    }
}

/// Puts the terminal into its normal mode.
pub(crate) fn give_back() {
    let mut out = io::stderr();
    let _ = queue!(out, event::DisableBracketedPaste, cursor::Show, ResetColor);
    let _ = out.flush();
    let _ = terminal::disable_raw_mode();
}

impl<'a> Terminal<'a> {
    /// Whether questions can be asked: a person can type and see them.
    #[must_use]
    pub fn is_usable() -> bool {
        let is_dumb = std::env::var_os("TERM").is_some_and(|term| term == "dumb");
        io::stdin().is_terminal() && io::stderr().is_terminal() && !is_dumb
    }

    /// Prepares to ask questions. `stop` is asked again and again whether the
    /// process was told to end. `abandon` ends it when a question cannot end any
    /// more, because its terminal is gone.
    #[must_use]
    pub fn new(hints: Hints, stop: &'a (dyn Fn() -> bool + Sync), abandon: fn() -> !) -> Self {
        let no_color = std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
        Self {
            out: io::stderr(),
            has_color: !no_color,
            hints,
            stop,
            abandon,
            answered: Vec::new(),
        }
    }

    /// Shows a question until it is answered.
    ///
    /// # Errors
    ///
    /// Fails when the terminal cannot be read or written.
    pub fn ask<P: Prompt>(&mut self, prompt: &mut P) -> io::Result<Reply<P::Answer>> {
        let stop = self.stop;
        // A terminal that goes away also fails to be set up or drawn on. The
        // signal about it can come later, or never.
        self.watched(prompt).or_else(|error| {
            if stop() || watch::is_gone() {
                Ok(Reply::Stop)
            } else {
                Err(error)
            }
        })
    }

    /// Shows a question, and ends the process when it cannot end itself.
    fn watched<P: Prompt>(&mut self, prompt: &mut P) -> io::Result<Reply<P::Answer>> {
        let raw = RawMode::enter()?;
        let (open, is_open) = mpsc::channel();
        let (stop, abandon) = (self.stop, self.abandon);
        let reply = thread::scope(|scope| {
            scope.spawn(move || watch::watch(&is_open, stop, abandon));
            // Dropped with the end of the question, also when that is a panic.
            let _open: mpsc::Sender<()> = open;
            self.run(prompt)
        });
        drop(raw);
        reply
    }

    fn run<P: Prompt>(&mut self, prompt: &mut P) -> io::Result<Reply<P::Answer>> {
        let mut shown = Frame::default();
        loop {
            let (columns, height) = size();
            let frame = prompt.frame(&self.hints, columns, height);
            self.draw(&shown, &frame, columns)?;
            shown = frame;
            let reply = loop {
                if (self.stop)() {
                    break Some(Reply::Stop);
                }
                if !event::poll(PATIENCE)? {
                    continue;
                }
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Release => {}
                    Event::Key(key) => {
                        let control = key.modifiers.contains(KeyModifiers::CONTROL);
                        let step = match key.code {
                            KeyCode::Char('c' | 'd') if control => Step::Done(Reply::Stop),
                            KeyCode::Esc => Step::Done(Reply::Back),
                            _ => prompt.key(key),
                        };
                        match step {
                            Step::Done(reply) => break Some(reply),
                            Step::Open => break None,
                        }
                    }
                    Event::Paste(text) => {
                        prompt.paste(&text);
                        break None;
                    }
                    Event::Resize(..) => break None,
                    _ => {}
                }
            };
            let Some(reply) = reply else { continue };
            self.erase(&shown, columns)?;
            match &reply {
                Reply::Answer(answer) => {
                    let (question, answer) = prompt.summary(answer);
                    self.leave(&question, &answer)?;
                }
                Reply::Back => self.take_back()?,
                Reply::Stop => {}
            }
            self.out.flush()?;
            return Ok(reply);
        }
    }

    /// Leaves an answered question on the screen.
    fn leave(&mut self, question: &str, answer: &str) -> io::Result<()> {
        let columns = size().0;
        let mut line = Frame::default();
        line.text("", question, Look::Quiet, columns);
        line.text("  ", answer, Look::Plain, columns);
        self.answered.push(
            line.rows
                .iter()
                .map(|row| row.text.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
        );
        for row in &line.rows {
            self.put(row)?;
            queue!(self.out, crossterm::style::Print("\r\n"))?;
        }
        Ok(())
    }

    /// Removes the question that is asked again now.
    fn take_back(&mut self) -> io::Result<()> {
        let Some(lines) = self.answered.pop() else {
            return Ok(());
        };
        let columns = size().0;
        let rows: usize = lines.lines().map(|line| rows_of(line, columns)).sum();
        self.up(rows)?;
        queue!(self.out, Clear(ClearType::FromCursorDown))
    }

    /// Replaces what is shown by a new frame, in one write.
    fn draw(&mut self, shown: &Frame, frame: &Frame, columns: usize) -> io::Result<()> {
        queue!(self.out, cursor::Hide)?;
        self.erase(shown, columns)?;
        for (index, row) in frame.rows.iter().enumerate() {
            if index > 0 {
                queue!(self.out, crossterm::style::Print("\r\n"))?;
            }
            self.put(row)?;
        }
        if let Some((row, column)) = frame.cursor {
            self.up(frame.rows.len().saturating_sub(row + 1))?;
            let column = u16::try_from(column).unwrap_or(u16::MAX);
            queue!(self.out, cursor::MoveToColumn(column), cursor::Show)?;
        }
        self.out.flush()
    }

    /// Clears a frame and puts the cursor where it began.
    fn erase(&mut self, frame: &Frame, columns: usize) -> io::Result<()> {
        let last = frame.rows.len().saturating_sub(1);
        // A terminal that became narrower has broken the lines again.
        let above: usize = frame.rows[..frame.cursor.map_or(last, |(row, _)| row)]
            .iter()
            .map(|row| rows_of(&row.text, columns))
            .sum();
        self.up(above)?;
        queue!(
            self.out,
            cursor::MoveToColumn(0),
            Clear(ClearType::FromCursorDown)
        )
    }

    fn up(&mut self, rows: usize) -> io::Result<()> {
        match u16::try_from(rows) {
            Ok(0) | Err(_) => Ok(()),
            Ok(rows) => queue!(self.out, cursor::MoveUp(rows)),
        }
    }

    fn put(&mut self, row: &Row) -> io::Result<()> {
        use crossterm::style::Print;
        if !self.has_color || row.look == Look::Plain {
            return queue!(self.out, Print(&row.text));
        }
        match row.look {
            Look::Question => queue!(self.out, SetAttribute(Attribute::Bold))?,
            Look::Active => queue!(self.out, SetForegroundColor(Color::Cyan))?,
            Look::Problem => queue!(self.out, SetForegroundColor(Color::Red))?,
            Look::Quiet | Look::Plain => queue!(self.out, SetForegroundColor(Color::DarkGrey))?,
        }
        queue!(
            self.out,
            Print(&row.text),
            SetAttribute(Attribute::Reset),
            ResetColor
        )
    }
}

/// Columns and rows of the terminal.
fn size() -> (usize, usize) {
    let (columns, rows) = terminal::size()
        .ok()
        .filter(|(columns, rows)| *columns > 0 && *rows > 0)
        .unwrap_or(SIZE);
    // The last column stays free: some terminals break the line there.
    (usize::from(columns).saturating_sub(1).max(1), rows.into())
}

/// The rows a line takes in a terminal with `columns` usable columns.
fn rows_of(line: &str, columns: usize) -> usize {
    wrap::width(line).div_ceil(columns + 1).max(1)
}
