//! The questions of a new project, one after another and back again.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use scaffold_answers::{Answers, Choice, Given, Slug, check_line};
use scaffold_catalog::{QuestionKind, Stage};
use scaffold_compose::Engine;
use scaffold_plan::{State, Target};
use scaffold_prompt::{Choose, Hints, Item, Prompt, Reply, Terminal, Typed};
use scaffold_questions::Step;
use scaffold_tree::written;

use crate::outcome::Failure;
use crate::texts::{fill, text};
use crate::{project, report};

const NAME: &str = "project.name";
const DIRECTORY: &str = "directory";
const SLUG: &str = "project.slug";
const HOLDER: &str = "project.copyright_holder";
/// The questions that are not in the catalog, because every project has them.
const OWN: &[&str] = &[NAME, DIRECTORY, SLUG, HOLDER];

/// What the user said to the review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Decision {
    Write,
    Back,
}

/// The next question.
enum Page<'a> {
    Name,
    Directory,
    Slug(String),
    Holder,
    Catalog(Step<'a>),
}

pub(crate) struct Wizard<'a, 't, 's> {
    engine: &'a Engine,
    terminal: &'t mut Terminal<'s>,
    /// The directory from the command line. It is then not asked for.
    target: Option<Target>,
    answers: BTreeMap<String, Choice>,
    /// Answers taken back, shown again when their question returns.
    earlier: BTreeMap<String, Choice>,
    /// The keys that were asked, in order.
    asked: Vec<String>,
}

/// The texts around every question.
pub(crate) fn hints() -> Hints {
    Hints {
        one: text("hint.one"),
        several: text("hint.several"),
        typed: text("hint.typed"),
        back: text("hint.back"),
        default: text("hint.default"),
    }
}

fn terminal_failure(error: &io::Error) -> Failure {
    Failure::Failed(fill("error.terminal", &[("reason", &error.to_string())]))
}

fn problem(reason: &impl ToString) -> String {
    fill("ask.problem", &[("reason", &reason.to_string())])
}

impl<'a, 't, 's> Wizard<'a, 't, 's> {
    pub(crate) fn new(
        engine: &'a Engine,
        terminal: &'t mut Terminal<'s>,
        target: Option<Target>,
    ) -> Self {
        Self {
            engine,
            terminal,
            target,
            answers: BTreeMap::new(),
            earlier: BTreeMap::new(),
            asked: Vec::new(),
        }
    }

    /// Asks until every question is answered.
    pub(crate) fn fill(&mut self) -> Result<(Target, Answers), Failure> {
        while let Some((key, page)) = self.next()? {
            match self.ask(&key, &page)? {
                Reply::Answer(answer) => {
                    self.earlier.remove(&key);
                    self.answers.insert(key.clone(), answer);
                    self.asked.push(key);
                }
                Reply::Back => self.take_back(),
                Reply::Stop => return Err(Failure::Stopped),
            }
        }
        let target = match &self.target {
            Some(target) => target.clone(),
            None => Target::inspect(&home(&self.typed(DIRECTORY)))?,
        };
        let slug = Slug::new(&self.typed(SLUG)).ok();
        let given = Given {
            name: Some(self.typed(NAME)),
            slug,
            copyright_holder: Some(self.typed(HOLDER)),
            choices: self.choices(),
            ..Given::default()
        };
        let answers = project::complete(self.engine, given, target.path())?;
        Ok((target, answers))
    }

    /// Asks whether to write what the review showed.
    pub(crate) fn confirm(&mut self) -> Result<Decision, Failure> {
        let options = [
            text("review.create"),
            text("review.back"),
            text("review.cancel"),
        ];
        match self.pick(&text("review.confirm"), &options, true)? {
            Reply::Answer(0) => Ok(Decision::Write),
            Reply::Answer(1) => {
                // The review itself is the last thing on the screen.
                self.take_back();
                Ok(Decision::Back)
            }
            Reply::Back => {
                self.take_back();
                Ok(Decision::Back)
            }
            Reply::Answer(_) => Err(Failure::Cancelled),
            Reply::Stop => Err(Failure::Stopped),
        }
    }

    /// Asks whether to apply a plan to an existing project.
    pub(crate) fn confirm_change(&mut self) -> Result<(), Failure> {
        let options = [text("review.create"), text("review.cancel")];
        match self.pick(&text("review.apply"), &options, false)? {
            Reply::Answer(0) => Ok(()),
            Reply::Stop => Err(Failure::Stopped),
            _ => Err(Failure::Cancelled),
        }
    }

    fn pick(
        &mut self,
        question: &str,
        options: &[String],
        has_back: bool,
    ) -> Result<Reply<usize>, Failure> {
        let items = options.iter().map(|label| Item {
            label: label.clone(),
            reason: String::new(),
        });
        let mut list = Choose::one(question, items.collect(), 0, None).with_back(has_back);
        Ok(match self.show(&mut list)? {
            Reply::Answer(chosen) => Reply::Answer(chosen.first().copied().unwrap_or(usize::MAX)),
            Reply::Back => Reply::Back,
            Reply::Stop => Reply::Stop,
        })
    }

    fn take_back(&mut self) {
        if let Some(key) = self.asked.pop()
            && let Some(answer) = self.answers.remove(&key)
        {
            self.earlier.insert(key, answer);
        }
    }

    fn show<P: Prompt>(&mut self, prompt: &mut P) -> Result<Reply<P::Answer>, Failure> {
        self.terminal
            .ask(prompt)
            .map_err(|error| terminal_failure(&error))
    }

    /// The first question without an answer.
    fn next(&self) -> Result<Option<(String, Page<'a>)>, Failure> {
        let is_open = |key: &str| !self.answers.contains_key(key);
        let own = |key: &str, page| Ok(Some((key.to_owned(), page)));
        if is_open(NAME) {
            return own(NAME, Page::Name);
        }
        if is_open(DIRECTORY) && self.target.is_none() {
            return own(DIRECTORY, Page::Directory);
        }
        if let Err(reason) = Slug::derive(&self.typed(NAME))
            && is_open(SLUG)
        {
            return own(SLUG, Page::Slug(reason.to_string()));
        }
        let step = self
            .engine
            .questions()
            .next(&self.choices())
            .map_err(|error| Failure::Failed(error.to_string()))?;
        match step {
            Some(step) if step.question.stage == Stage::Project => {
                Ok(Some((step.key.clone(), Page::Catalog(step))))
            }
            _ if is_open(HOLDER) => own(HOLDER, Page::Holder),
            step => Ok(step.map(|step| (step.key.clone(), Page::Catalog(step)))),
        }
    }

    /// The answers to questions of the catalog.
    fn choices(&self) -> BTreeMap<String, Choice> {
        self.answers
            .iter()
            .filter(|(key, _)| !OWN.contains(&key.as_str()))
            .map(|(key, choice)| (key.clone(), choice.clone()))
            .collect()
    }

    fn typed(&self, key: &str) -> String {
        let choice = self.answers.get(key);
        choice
            .and_then(|choice| choice.values().first().cloned())
            .unwrap_or_default()
    }

    fn ask(&mut self, key: &str, page: &Page<'a>) -> Result<Reply<Choice>, Failure> {
        let earlier = self.earlier.get(key).cloned();
        let suggestion = |default: String| match &earlier {
            Some(choice) => choice.values().join(", "),
            None => default,
        };
        let has_back = !self.asked.is_empty();
        let mut typed = match page {
            Page::Catalog(step) if step.question.kind != QuestionKind::Names => {
                let reply = self.ask_options(step, earlier.as_ref(), has_back)?;
                let Reply::Answer(choice) = &reply else {
                    return Ok(reply);
                };
                let Err(reason) = self.engine.questions().check(step, choice) else {
                    return Ok(reply);
                };
                // Asked again, with what was marked.
                report::note(&problem(&reason));
                self.earlier.insert(key.to_owned(), choice.clone());
                return self.ask(key, page);
            }
            Page::Catalog(step) => return self.ask_names(step, &suggestion, has_back),
            Page::Name => {
                let directory = self.target.as_ref().and_then(|t| t.path().file_name());
                let default = directory.map(|name| name.to_string_lossy().trim().to_owned());
                Typed::new(
                    &text("ask.name"),
                    &suggestion(default.unwrap_or_default()),
                    |name| check_line(name).map_err(|reason| problem(&reason)),
                )
            }
            Page::Directory => {
                let default = Slug::derive(&self.typed(NAME)).map(|slug| slug.to_string());
                Typed::new(
                    &text("ask.directory"),
                    &suggestion(default.unwrap_or_default()),
                    check_directory,
                )
            }
            Page::Slug(reason) => {
                Typed::new(&text("ask.slug"), &suggestion(String::new()), |slug| {
                    Slug::new(slug)
                        .map(|_| ())
                        .map_err(|reason| problem(&reason))
                })
                .with_note(&fill("ask.slug_note", &[("reason", reason)]))
            }
            Page::Holder => Typed::new(
                &text("ask.holder"),
                &suggestion(project::default_holder(&self.typed(NAME))),
                |holder| check_line(holder).map_err(|reason| problem(&reason)),
            ),
        }
        .with_back(has_back);
        Ok(map(self.show(&mut typed)?, Choice::One))
    }

    fn label(&self, step: &Step<'_>) -> String {
        let messages = &self.engine.catalog().messages;
        let label = messages.fill(&format!("question.{}.label", step.question.id), &[]);
        match &step.service {
            Some(service) => format!("{label} ({service})"),
            None => label,
        }
    }

    fn ask_options(
        &mut self,
        step: &Step<'a>,
        earlier: Option<&Choice>,
        has_back: bool,
    ) -> Result<Reply<Choice>, Failure> {
        let messages = &self.engine.catalog().messages;
        let items: Vec<Item> = step
            .options
            .iter()
            .map(|option| {
                let id = format!("option.{}.{}", option.question, option.value);
                Item {
                    label: messages.fill(&format!("{id}.label"), &[]),
                    reason: messages.fill(&format!("{id}.reason"), &[]),
                }
            })
            .collect();
        let start = earlier.unwrap_or(&step.default).values();
        let is_start = |index: usize| start.contains(&step.options[index].value);
        let label = self.label(step);
        let is_one = step.question.kind == QuestionKind::One;
        let mut list = if is_one {
            let active = (0..items.len()).find(|index| is_start(*index)).unwrap_or(0);
            // The options are ordered by rank, and the first is the default.
            Choose::one(&label, items, active, Some(0))
        } else {
            let checked = (0..items.len()).map(is_start).collect();
            Choose::several(&label, items, checked)
        }
        .with_back(has_back);
        Ok(map(self.show(&mut list)?, |chosen| {
            let mut values = chosen
                .iter()
                .map(|index| step.options[*index].value.clone());
            if is_one {
                Choice::One(values.next().unwrap_or_default())
            } else {
                Choice::Many(values.collect())
            }
        }))
    }

    fn ask_names(
        &mut self,
        step: &Step<'a>,
        suggestion: &dyn Fn(String) -> String,
        has_back: bool,
    ) -> Result<Reply<Choice>, Failure> {
        let questions = self.engine.questions();
        let default = suggestion(step.default.values().join(", "));
        let mut typed = Typed::new(&self.label(step), &default, |names| {
            let checked = questions.check(step, &split(names));
            checked.map(|_| ()).map_err(|reason| problem(&reason))
        })
        .with_back(has_back);
        Ok(map(self.show(&mut typed)?, |names| split(&names)))
    }
}

fn map<A, B>(reply: Reply<A>, change: impl FnOnce(A) -> B) -> Reply<B> {
    match reply {
        Reply::Answer(answer) => Reply::Answer(change(answer)),
        Reply::Back => Reply::Back,
        Reply::Stop => Reply::Stop,
    }
}

/// Names separated by commas or spaces.
fn split(names: &str) -> Choice {
    let names = names.split([',', ' ']).filter(|name| !name.is_empty());
    Choice::Many(names.map(str::to_owned).collect())
}

/// Says early what would be refused when the project is written.
fn check_directory(directory: &str) -> Result<(), String> {
    if directory.is_empty() {
        return Err(problem(&scaffold_answers::NameError::Empty));
    }
    let target = Target::inspect(&home(directory)).map_err(|reason| problem(&reason))?;
    // As typed, apart from the prefix no message keeps.
    let shown = written(Path::new(directory));
    let reason = match target.state() {
        State::Project(_) => fill("ask.is_project", &[("directory", &shown)]),
        State::Unfinished => fill("ask.unfinished", &[("directory", &shown)]),
        State::Missing | State::Empty | State::Repository => return Ok(()),
    };
    Err(problem(&reason))
}

/// Shells replace `~` in arguments; here nobody else does.
fn home(directory: &str) -> PathBuf {
    let below = match directory.strip_prefix('~') {
        Some("") => Some(""),
        Some(rest) => rest.strip_prefix('/'),
        None => None,
    };
    match (below, std::env::home_dir()) {
        (Some(below), Some(home)) => home.join(below),
        _ => Path::new(directory).to_path_buf(),
    }
}

#[cfg(test)]
mod tests;
