use std::collections::{BTreeMap, BTreeSet};

use scaffold_answers::Given;
use scaffold_catalog::{Catalog, CatalogOption, QuestionKind};
use scaffold_manifest::{Library, Problem};

use crate::interaction::{conflict, interact};
use crate::walk::{Choices, Walk};

const PLACE: &str = "catalog/matrix.toml";

/// The question and value of an option.
type OptionId = (String, String);

/// What the tested combinations prove.
#[derive(Debug, Clone, Default)]
pub struct Coverage {
    combinations: Vec<BTreeSet<OptionId>>,
    /// Pairs that cannot be in one project.
    conflicts: BTreeSet<(OptionId, OptionId)>,
    /// Pairs that must be tested together.
    interactions: BTreeSet<(OptionId, OptionId)>,
    /// Whether options held back are offered, too.
    with_held_back: bool,
}

fn id(option: &CatalogOption) -> OptionId {
    (option.question.clone(), option.value.clone())
}

/// A pair in one order, so that it is found from either side.
fn pair(a: &CatalogOption, b: &CatalogOption) -> (OptionId, OptionId) {
    let (a, b) = (id(a), id(b));
    if a <= b { (a, b) } else { (b, a) }
}

impl Coverage {
    /// Reads the combinations and computes which options affect each other.
    ///
    /// # Errors
    ///
    /// Returns every combination whose answers do not fit the questions.
    pub fn new(catalog: &Catalog, library: &Library) -> Result<Self, Vec<Problem>> {
        let mut coverage = Self::default();
        for (index, a) in catalog.options.iter().enumerate() {
            for b in &catalog.options[index + 1..] {
                if conflict(library, a, b) {
                    coverage.conflicts.insert(pair(a, b));
                } else if interact(library, a, b) {
                    coverage.interactions.insert(pair(a, b));
                }
            }
        }
        let mut problems = Vec::new();
        for combination in &catalog.combinations {
            match combination_choices(&combination.answers)
                .and_then(|choices| coverage.untested_walk(catalog, &choices))
            {
                Ok(options) => coverage.combinations.push(options),
                Err(reason) => problems.push(Problem::new(
                    PLACE,
                    format!("the combination `{}`: {reason}", combination.id),
                )),
            }
        }
        if problems.is_empty() {
            Ok(coverage)
        } else {
            Err(problems)
        }
    }

    /// Resolves answers against every option, tested or not.
    fn untested_walk(
        &self,
        catalog: &Catalog,
        choices: &Choices,
    ) -> Result<BTreeSet<OptionId>, String> {
        let filter = |option: &CatalogOption, chosen: &[&CatalogOption]| {
            chosen.iter().all(|other| self.fit(option, other))
        };
        let walk = Walk::run(catalog, choices, &filter, true).map_err(|e| e.to_string())?;
        Ok(walk
            .answered
            .iter()
            .flat_map(|answered| answered.options.iter().map(|option| id(option)))
            .collect())
    }

    fn fit(&self, a: &CatalogOption, b: &CatalogOption) -> bool {
        !self.conflicts.contains(&pair(a, b))
    }

    /// Whether some combination holds the option.
    fn is_tested(&self, option: &CatalogOption) -> bool {
        let option = id(option);
        self.combinations.iter().any(|set| set.contains(&option))
    }

    fn are_tested_together(&self, a: &CatalogOption, b: &CatalogOption) -> bool {
        let (a, b) = pair(a, b);
        self.combinations
            .iter()
            .any(|set| set.contains(&a) && set.contains(&b))
    }

    pub(crate) fn includes_held_back(&self) -> bool {
        self.with_held_back
    }

    /// Offers options held back, too: for the checks that prove them.
    #[must_use]
    pub fn with_held_back(mut self) -> Self {
        self.with_held_back = true;
        self
    }

    /// Whether the option may be offered next to those already chosen: it is
    /// tested and not held back, fits all of them, and is tested with each it
    /// can affect.
    #[must_use]
    pub fn offers(&self, option: &CatalogOption, chosen: &[&CatalogOption]) -> bool {
        (self.with_held_back || option.held_back.is_none())
            && self.is_tested(option)
            && chosen.iter().all(|other| {
                self.fit(option, other)
                    && (!self.interactions.contains(&pair(option, other))
                        || self.are_tested_together(option, other))
            })
    }

    /// Every option, interacting pair and default no combination covers.
    #[must_use]
    pub fn problems(&self, catalog: &Catalog) -> Vec<Problem> {
        let mut problems = Vec::new();
        for option in catalog.options.iter().filter(|o| !self.is_tested(o)) {
            let modules = option.modules.join("`, `");
            problems.push(Problem::new(
                PLACE,
                format!("no combination holds `{option}`, so its module `{modules}` is not tested"),
            ));
        }
        for (index, a) in catalog.options.iter().enumerate() {
            for b in &catalog.options[index + 1..] {
                if self.interactions.contains(&pair(a, b))
                    && can_meet(catalog, a, b)
                    && !self.are_tested_together(a, b)
                {
                    problems.push(Problem::new(
                        PLACE,
                        format!(
                            "`{a}` and `{b}` can affect each other and no combination holds both"
                        ),
                    ));
                }
            }
        }
        match self.untested_walk(catalog, &Choices::new()) {
            Ok(defaults) if self.combinations.contains(&defaults) => {}
            _ => problems.push(Problem::new(
                PLACE,
                "no combination is exactly the default of every question",
            )),
        }
        problems
    }
}

/// The answers of a tested combination.
///
/// # Errors
///
/// Fails when they are not written like an answers file.
pub fn combination_choices(answers: &toml::Table) -> Result<Choices, String> {
    let mut answers = answers.clone();
    answers.insert(
        "schema".to_owned(),
        toml::Value::Integer(scaffold_answers::SCHEMA),
    );
    let given = Given::parse(&answers.to_string()).map_err(|e| e.to_string())?;
    Ok(given.choices)
}

/// Whether answers exist that choose both options.
fn can_meet(catalog: &Catalog, a: &CatalogOption, b: &CatalogOption) -> bool {
    let mut needed: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut open: Vec<(&str, Vec<&str>)> = [a, b]
        .map(|option| (option.question.as_str(), vec![option.value.as_str()]))
        .to_vec();
    while let Some((id, values)) = open.pop() {
        let Some(question) = catalog.question(id) else {
            return false;
        };
        for condition in &question.when {
            let values = condition.values.iter().map(String::as_str).collect();
            open.push((&condition.question, values));
        }
        // A question asked per service, or with several answers, can hold
        // different values at once.
        if question.kind != QuestionKind::One || question.each.is_some() {
            continue;
        }
        let allowed = needed.entry(id).or_insert_with(|| values.clone());
        allowed.retain(|value| values.contains(value));
        if allowed.is_empty() {
            return false;
        }
    }
    true
}
