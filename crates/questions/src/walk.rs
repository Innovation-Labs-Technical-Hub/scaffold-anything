use std::collections::{BTreeMap, BTreeSet};

use scaffold_answers::{Choice, Slug};
use scaffold_catalog::{Catalog, CatalogOption, Question, QuestionKind};

use crate::{FlowError, HeldBack};

/// Answers to the questions of the catalog, by key.
pub type Choices = BTreeMap<String, Choice>;

/// A question that waits for its answer.
#[derive(Debug, Clone)]
pub struct Step<'a> {
    /// The question.
    pub question: &'a Question,
    /// The service it is asked for.
    pub service: Option<String>,
    /// Its key in an answers file.
    pub key: String,
    /// The options offered, highest rank first. Empty for names.
    pub options: Vec<&'a CatalogOption>,
    /// The answer taken when the user gives none.
    pub default: Choice,
}

/// A question with its answer.
#[derive(Debug, Clone)]
pub struct Answered<'a> {
    /// The question.
    pub question: &'a Question,
    /// The service it was asked for.
    pub service: Option<String>,
    /// Its key in an answers file.
    pub key: String,
    /// The answer.
    pub choice: Choice,
    /// The options chosen. Empty for names.
    pub options: Vec<&'a CatalogOption>,
    /// Whether only one option was left, so the question was not shown.
    pub settled: bool,
}

/// Decides whether an option may be offered next to those already chosen.
pub(crate) type Filter<'f> = &'f dyn Fn(&CatalogOption, &[&CatalogOption]) -> bool;

/// One pass over the tree with the answers known so far.
pub(crate) struct Walk<'a> {
    pub(crate) answered: Vec<Answered<'a>>,
    /// The first question without an answer. `None` when all are answered.
    pub(crate) open: Option<Step<'a>>,
}

impl<'a> Walk<'a> {
    /// Walks the tree. With `defaults`, questions without an answer take their
    /// default; without, the walk stops at the first of them.
    pub(crate) fn run(
        catalog: &'a Catalog,
        given: &Choices,
        filter: Filter<'_>,
        defaults: bool,
    ) -> Result<Self, FlowError> {
        let mut walk = Self {
            answered: Vec::new(),
            open: None,
        };
        for group in catalog.questions.chunk_by(|a, b| a.each == b.each) {
            let services = match group.first().and_then(|q| q.each.as_deref()) {
                None => vec![None],
                Some(names) => walk.values(names, None).into_iter().map(Some).collect(),
            };
            for service in services {
                for question in group {
                    let Some(step) = walk.step(catalog, question, service.as_deref(), filter)
                    else {
                        continue;
                    };
                    let settled = question.fixed
                        || question.kind == QuestionKind::One && step.options.len() == 1;
                    let choice = match given.get(&step.key) {
                        Some(choice) => check(&step, choice)?,
                        None if defaults || settled => step.default.clone(),
                        None => {
                            walk.open = Some(step);
                            return Ok(walk);
                        }
                    };
                    walk.answered.push(answered(step, choice, settled));
                }
            }
        }
        walk.refuse_unused(catalog, given, filter)?;
        Ok(walk)
    }

    /// The question as it stands now, or `None` when it does not apply.
    fn step(
        &self,
        catalog: &'a Catalog,
        question: &'a Question,
        service: Option<&str>,
        filter: Filter<'_>,
    ) -> Option<Step<'a>> {
        let applies = question.when.iter().all(|condition| {
            self.values(&condition.question, service)
                .iter()
                .any(|value| condition.values.contains(value))
        });
        if !applies {
            return None;
        }
        let chosen: Vec<&CatalogOption> = self
            .answered
            .iter()
            .flat_map(|answered| answered.options.iter().copied())
            .collect();
        let options: Vec<&CatalogOption> = catalog
            .options_of(&question.id)
            .filter(|option| filter(option, &chosen))
            .collect();
        let default = match question.kind {
            QuestionKind::Names => Choice::Many(question.default.clone()),
            QuestionKind::One => Choice::One(options.first()?.value.clone()),
            QuestionKind::Several if options.is_empty() => return None,
            QuestionKind::Several => Choice::Many(
                options
                    .iter()
                    .map(|option| &option.value)
                    .filter(|value| question.default.contains(value))
                    .cloned()
                    .collect(),
            ),
        };
        Some(Step {
            question,
            service: service.map(str::to_owned),
            key: question.key(service),
            options,
            default,
        })
    }

    /// The values chosen for a question: for `service` when it is asked per
    /// service, otherwise for every service together.
    fn values(&self, question: &str, service: Option<&str>) -> Vec<String> {
        self.answered
            .iter()
            .filter(|answered| answered.question.id == question)
            .filter(|answered| {
                service.is_none()
                    || answered.service.is_none()
                    || answered.service.as_deref() == service
            })
            .flat_map(|answered| answered.choice.values().iter().cloned())
            .collect()
    }

    /// Refuses answers to questions that were not asked.
    fn refuse_unused(
        &self,
        catalog: &Catalog,
        given: &Choices,
        filter: Filter<'_>,
    ) -> Result<(), FlowError> {
        let used: BTreeSet<&str> = self.answered.iter().map(|a| a.key.as_str()).collect();
        for (key, choice) in given {
            if used.contains(key.as_str()) {
                continue;
            }
            let Some(question) = catalog.questions.iter().find(|q| matches(q, key)) else {
                return Err(FlowError::UnknownKey {
                    key: key.clone(),
                    closest: closest(catalog, key),
                });
            };
            let offers = catalog.options_of(&question.id).any(|o| filter(o, &[]));
            return Err(match choice.values().first() {
                Some(value) if !offers && question.kind != QuestionKind::Names => {
                    FlowError::NotOffered {
                        key: key.clone(),
                        value: value.clone(),
                        allowed: Vec::new(),
                    }
                }
                _ => FlowError::NotAsked { key: key.clone() },
            });
        }
        Ok(())
    }
}

fn answered(step: Step<'_>, choice: Choice, settled: bool) -> Answered<'_> {
    let options = step
        .options
        .into_iter()
        .filter(|option| choice.values().contains(&option.value))
        .collect();
    Answered {
        question: step.question,
        service: step.service,
        key: step.key,
        choice,
        options,
        settled,
    }
}

/// Every option among the answers that is held back, each once.
pub(crate) fn held_back(catalog: &Catalog, given: &Choices) -> Vec<HeldBack> {
    let mut held = Vec::new();
    for (key, choice) in given {
        let Some(question) = catalog.questions.iter().find(|q| matches(q, key)) else {
            continue;
        };
        for option in catalog.options_of(&question.id) {
            if let Some(reason) = &option.held_back
                && choice.values().contains(&option.value)
            {
                held.push(HeldBack {
                    key: key.clone(),
                    value: option.value.clone(),
                    reason: reason.clone(),
                });
            }
        }
    }
    held
}

/// Checks an answer against its question and puts it into its one form.
pub(crate) fn check(step: &Step<'_>, choice: &Choice) -> Result<Choice, FlowError> {
    let key = || step.key.clone();
    match (step.question.kind, choice) {
        (QuestionKind::One, Choice::Many(_)) => {
            return Err(FlowError::WrongShape {
                key: key(),
                list: false,
            });
        }
        (QuestionKind::Several | QuestionKind::Names, Choice::One(_)) => {
            return Err(FlowError::WrongShape {
                key: key(),
                list: true,
            });
        }
        _ => {}
    }
    if step.question.kind == QuestionKind::Names {
        return check_names(step, choice.values());
    }
    for value in choice.values() {
        if !step.options.iter().any(|option| option.value == *value) {
            return Err(FlowError::NotOffered {
                key: key(),
                value: value.clone(),
                allowed: step.options.iter().map(|o| o.value.clone()).collect(),
            });
        }
    }
    for option in &step.options {
        let is_chosen = |value: &String| choice.values().contains(value);
        if let Some(needed) = option.needs.iter().find(|needed| !is_chosen(needed))
            && is_chosen(&option.value)
        {
            return Err(FlowError::Needs {
                key: key(),
                value: option.value.clone(),
                needed: needed.clone(),
            });
        }
    }
    Ok(match choice {
        Choice::One(_) => choice.clone(),
        // In the order of the options, however they were given.
        Choice::Many(values) => Choice::Many(
            step.options
                .iter()
                .map(|option| &option.value)
                .filter(|value| values.contains(value))
                .cloned()
                .collect(),
        ),
    })
}

fn check_names(step: &Step<'_>, names: &[String]) -> Result<Choice, FlowError> {
    if names.is_empty() {
        return Ok(step.default.clone());
    }
    let mut unique = BTreeSet::new();
    for name in names {
        Slug::new(name).map_err(|problem| FlowError::Name {
            key: step.key.clone(),
            value: name.clone(),
            problem,
        })?;
        if step.question.fixed && !step.default.values().contains(name) {
            return Err(FlowError::NotOffered {
                key: step.key.clone(),
                value: name.clone(),
                allowed: step.default.values().to_vec(),
            });
        }
        unique.insert(name.clone());
    }
    Ok(Choice::Many(unique.into_iter().collect()))
}

/// Whether `key` is a key of `question`, for any service.
fn matches(question: &Question, key: &str) -> bool {
    match (&question.each, question.id.rsplit_once('.')) {
        (Some(_), Some((group, name))) => key
            .strip_prefix(group)
            .and_then(|rest| rest.strip_suffix(name))
            .is_some_and(|middle| {
                middle.len() > 2 && middle.starts_with('.') && middle.ends_with('.')
            }),
        _ => question.id == key,
    }
}

fn closest(catalog: &Catalog, key: &str) -> Option<String> {
    const PROJECT_KEYS: &[&str] = &[
        "project.name",
        "project.slug",
        "project.copyright_holder",
        "project.year",
    ];
    catalog
        .questions
        .iter()
        .map(|question| question.id.as_str())
        .chain(PROJECT_KEYS.iter().copied())
        .map(|known| (distance(key, known), known))
        .filter(|(distance, known)| *distance <= known.len() / 3)
        .min()
        .map(|(_, known)| known.to_owned())
}

/// The number of letters to add, remove or change to get from `a` to `b`.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let changed = diagonal + usize::from(x != *y);
            diagonal = row[j + 1];
            row[j + 1] = changed.min(row[j] + 1).min(diagonal + 1);
        }
    }
    row[b.len()]
}
