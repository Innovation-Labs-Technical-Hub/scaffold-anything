use std::collections::{BTreeMap, BTreeSet};

use scaffold_manifest::{Library, Problem, SourceFile};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::{
    CatalogOption, Messages, Question, QuestionKind, StoredLock, Versions, workspace_lock,
};

/// A set of answers that CI generates, builds and tests.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Combination {
    /// Its name in reports.
    pub id: String,
    /// The answers, written as in an answers file.
    #[serde(default)]
    pub answers: toml::Table,
}

/// Everything under `catalog/`.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    /// The questions in the order they are asked.
    pub questions: Vec<Question>,
    /// The options, ordered by question and rank.
    pub options: Vec<CatalogOption>,
    /// The pinned versions.
    pub versions: Versions,
    /// The tested combinations.
    pub combinations: Vec<Combination>,
    /// Labels, help texts and reasons in English.
    pub messages: Messages,
    /// The lock files of the tested combinations.
    pub locks: Vec<StoredLock>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestionsFile {
    #[serde(default, rename = "question")]
    questions: Vec<Question>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct OptionsFile {
    #[serde(default, rename = "option")]
    options: Vec<CatalogOption>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct MatrixFile {
    #[serde(default, rename = "combination")]
    combinations: Vec<Combination>,
}

const QUESTIONS: &str = "questions.toml";
const OPTIONS: &str = "options.toml";
const VERSIONS: &str = "versions.toml";
const MATRIX: &str = "matrix.toml";
const MESSAGES: &str = "messages/en.toml";
const LOCKS: &str = "locks/";

impl Catalog {
    /// Reads the catalog from its files, given relative to `catalog/`.
    ///
    /// # Errors
    ///
    /// Returns every file that is missing or cannot be read.
    pub fn from_files(files: &[SourceFile]) -> Result<Self, Vec<Problem>> {
        let mut problems = Vec::new();
        let known = [QUESTIONS, OPTIONS, VERSIONS, MATRIX, MESSAGES];
        for file in files {
            if !file.path.starts_with(LOCKS) && !known.contains(&file.path.as_str()) {
                problems.push(Problem::new(place(&file.path), "is no file of the catalog"));
            }
        }
        let mut questions = read::<QuestionsFile>(files, QUESTIONS, &mut problems).questions;
        // A stable sort: inside a stage the file's order is the order.
        questions.sort_by_key(|question| question.stage);
        let mut options = read::<OptionsFile>(files, OPTIONS, &mut problems).options;
        options.sort_by(|a, b| (&a.question, a.rank).cmp(&(&b.question, b.rank)));
        let versions = read::<Versions>(files, VERSIONS, &mut problems);
        let combinations = read::<MatrixFile>(files, MATRIX, &mut problems).combinations;
        let messages = text(files, MESSAGES)
            .and_then(Messages::parse)
            .unwrap_or_else(|reason| {
                problems.push(Problem::new(place(MESSAGES), reason));
                Messages::default()
            });
        let locks = locks(files, &combinations, &mut problems);
        if problems.is_empty() {
            Ok(Self {
                questions,
                options,
                versions,
                combinations,
                messages,
                locks,
            })
        } else {
            Err(problems)
        }
    }

    /// The question with this id.
    #[must_use]
    pub fn question(&self, id: &str) -> Option<&Question> {
        self.questions.iter().find(|question| question.id == id)
    }

    /// The options of a question, highest rank first.
    pub fn options_of(&self, question: &str) -> impl Iterator<Item = &CatalogOption> {
        self.options
            .iter()
            .filter(move |option| option.question == question)
    }

    /// Checks that questions, options, texts and modules fit together, and
    /// that every version is pinned and licensed.
    #[must_use]
    pub fn problems(&self, library: &Library) -> Vec<Problem> {
        let mut problems = self.question_problems();
        problems.extend(self.option_problems(library));
        for module in library.iter() {
            let id = &module.manifest.module.summary;
            if self.messages.get(id).is_none() {
                problems.push(Problem::new(
                    format!("modules/{}/module.toml", module.id().replace('.', "/")),
                    format!("the text `{id}` is not in {}", place(MESSAGES)),
                ));
            }
        }
        for module in library.iter() {
            if let Some(lock) = &module.manifest.lock
                && !workspace_lock::is_known(&lock.file)
            {
                problems.push(Problem::new(
                    format!("modules/{}/module.toml", module.id().replace('.', "/")),
                    format!("the check cannot read a lock file like `{}`", lock.file),
                ));
            }
        }
        problems.extend(self.versions.problems(&place(VERSIONS)));
        problems.extend(crate::check_versions(&self.versions, library));
        problems.sort();
        problems
    }

    fn question_problems(&self) -> Vec<Problem> {
        let mut problems = Vec::new();
        let mut earlier: BTreeMap<&str, &Question> = BTreeMap::new();
        for question in &self.questions {
            let id = &question.id;
            let mut problem = |message| problems.push(Problem::new(place(QUESTIONS), message));
            let text = format!("question.{id}.label");
            if self.messages.get(&text).is_none() {
                problem(format!("the text `{text}` is not in {}", place(MESSAGES)));
            }
            if let Some(each) = &question.each {
                let names = earlier.get(each.as_str()).map(|q| q.kind);
                if names != Some(QuestionKind::Names) {
                    problem(format!(
                        "`{id}` repeats for `{each}`, which asks for no names before it"
                    ));
                }
                if !id.contains('.') {
                    problem(format!(
                        "`{id}` repeats, so its id needs a group: `<group>.{id}`"
                    ));
                }
            }
            for condition in &question.when {
                if !earlier.contains_key(condition.question.as_str()) {
                    problem(format!(
                        "`{id}` depends on `{}`, which is not asked before it",
                        condition.question
                    ));
                }
            }
            if question.kind == QuestionKind::Names && question.default.is_empty() {
                problem(format!("`{id}` asks for names and has no default"));
            }
            if question.kind == QuestionKind::One && !question.default.is_empty() {
                problem(format!(
                    "`{id}` has a default; the option ranked first is the default"
                ));
            }
            if question.fixed && question.kind != QuestionKind::Names {
                problem(format!("`{id}` is fixed, which only names can be"));
            }
            if earlier.insert(id, question).is_some() {
                problem(format!("`{id}` is asked twice"));
            }
        }
        problems
    }

    fn option_problems(&self, library: &Library) -> Vec<Problem> {
        let mut problems = Vec::new();
        let mut seen = BTreeSet::new();
        for option in &self.options {
            let mut problem = |message| problems.push(Problem::new(place(OPTIONS), message));
            match self.question(&option.question) {
                None => problem(format!("`{option}` answers a question that does not exist")),
                Some(question) if question.kind == QuestionKind::Names => {
                    problem(format!("`{option}` answers a question that asks for names"));
                }
                Some(_) => {}
            }
            for needed in &option.needs {
                let several = self.question(&option.question);
                let several = several.is_some_and(|q| q.kind == QuestionKind::Several);
                if !several
                    || !self
                        .options_of(&option.question)
                        .any(|o| o.value == *needed)
                {
                    problem(format!(
                        "`{option}` needs `{needed}`, which cannot be chosen with it"
                    ));
                }
            }
            if !seen.insert((&option.question, option.rank.to_string()))
                || !seen.insert((&option.question, format!("={}", option.value)))
            {
                problem(format!(
                    "`{option}` has the rank or value of another option"
                ));
            }
            if option
                .held_back
                .as_ref()
                .is_some_and(|why| why.trim().is_empty())
            {
                problem(format!("`{option}` is held back without a reason"));
            }
            for name in ["label", "reason"] {
                let text = format!("option.{}.{}.{name}", option.question, option.value);
                if self.messages.get(&text).is_none() {
                    problem(format!("the text `{text}` is not in {}", place(MESSAGES)));
                }
            }
            for module in &option.modules {
                if library.get(module).is_none() {
                    problem(format!(
                        "`{option}` needs the module `{module}`, which does not exist"
                    ));
                }
            }
        }
        problems
    }
}

fn place(file: &str) -> String {
    format!("catalog/{file}")
}

fn text<'a>(files: &'a [SourceFile], name: &str) -> Result<&'a str, String> {
    let file = files
        .iter()
        .find(|file| file.path == name)
        .ok_or("is missing")?;
    std::str::from_utf8(&file.bytes).map_err(|_| "is not UTF-8 text".to_owned())
}

/// The files in `locks/<combination>/`.
fn locks(
    files: &[SourceFile],
    combinations: &[Combination],
    problems: &mut Vec<Problem>,
) -> Vec<StoredLock> {
    let mut locks = Vec::new();
    for file in files {
        let Some(below) = file.path.strip_prefix(LOCKS) else {
            continue;
        };
        let mut problem = |message: &str| problems.push(Problem::new(place(&file.path), message));
        let (combination, name) = below.split_once('/').unwrap_or_default();
        if !combinations.iter().any(|known| known.id == combination) {
            problem("is in no directory of a tested combination");
        } else if !workspace_lock::is_known(name) {
            problem("is no lock file the check can read");
        } else if let Ok(text) = std::str::from_utf8(&file.bytes) {
            locks.push(StoredLock {
                combination: combination.to_owned(),
                file: name.to_owned(),
                text: text.to_owned(),
            });
        } else {
            problem("is not UTF-8 text");
        }
    }
    locks
}

fn read<T: DeserializeOwned + Default>(
    files: &[SourceFile],
    name: &str,
    problems: &mut Vec<Problem>,
) -> T {
    text(files, name)
        .and_then(|text| toml::from_str(text).map_err(|error| error.to_string()))
        .unwrap_or_else(|reason| {
            problems.push(Problem::new(place(name), reason.trim()));
            T::default()
        })
}
