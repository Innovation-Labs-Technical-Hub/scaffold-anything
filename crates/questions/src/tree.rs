use scaffold_answers::Choice;
use scaffold_catalog::{Catalog, CatalogOption, QuestionKind, Stage};
use scaffold_manifest::Problem;

use crate::walk::{Walk, check, held_back};
use crate::{Answered, Choices, Coverage, FlowError, Step};

/// The questions of a catalog, limited to what its combinations prove.
#[derive(Debug, Clone, Copy)]
pub struct QuestionTree<'a> {
    catalog: &'a Catalog,
    coverage: &'a Coverage,
}

impl<'a> QuestionTree<'a> {
    /// The questions of `catalog`, limited by what `coverage` proves.
    #[must_use]
    pub fn new(catalog: &'a Catalog, coverage: &'a Coverage) -> Self {
        Self { catalog, coverage }
    }

    fn walk(&self, given: &Choices, defaults: bool) -> Result<Walk<'a>, FlowError> {
        // All of them at once: a walk would stop at the first.
        if !self.coverage.includes_held_back() {
            let held = held_back(self.catalog, given);
            if !held.is_empty() {
                return Err(FlowError::HeldBack(held));
            }
        }
        let filter = |option: &CatalogOption, chosen: &[&CatalogOption]| {
            self.coverage.offers(option, chosen)
        };
        Walk::run(self.catalog, given, &filter, defaults)
    }

    /// The next question without an answer, or `None` when all have one.
    ///
    /// # Errors
    ///
    /// Fails when an answer does not fit.
    pub fn next(&self, given: &Choices) -> Result<Option<Step<'a>>, FlowError> {
        Ok(self.walk(given, false)?.open)
    }

    /// Every question that applies, with its answer; what is not given takes
    /// its default.
    ///
    /// # Errors
    ///
    /// Fails when an answer does not fit, or answers no question.
    pub fn resolve(&self, given: &Choices) -> Result<Vec<Answered<'a>>, FlowError> {
        Ok(self.walk(given, true)?.answered)
    }

    /// Checks one answer to a question that was just shown.
    ///
    /// # Errors
    ///
    /// Fails when the answer does not fit the question.
    pub fn check(&self, step: &Step<'_>, choice: &Choice) -> Result<Choice, FlowError> {
        check(step, choice)
    }

    /// Whether anything beyond the baseline can be created.
    #[must_use]
    pub fn offers_a_stack(&self) -> bool {
        self.catalog.options.iter().any(|option| {
            self.coverage.offers(option, &[])
                && self
                    .catalog
                    .question(&option.question)
                    .is_some_and(|question| question.stage > Stage::Project)
        })
    }

    /// What the tested combinations leave uncovered.
    #[must_use]
    pub fn coverage_problems(&self) -> Vec<Problem> {
        self.coverage.problems(self.catalog)
    }

    /// Every set of answers the questions allow. A question for names is
    /// answered with one name and with two.
    ///
    /// # Errors
    ///
    /// Fails when the tree refuses an answer it offered itself.
    pub fn every_combination(&self) -> Result<Vec<Choices>, FlowError> {
        let mut complete = Vec::new();
        let mut open = vec![Choices::new()];
        while let Some(choices) = open.pop() {
            match self.next(&choices)? {
                None => complete.push(choices),
                Some(step) => open.extend(answers(&step).into_iter().map(|answer| {
                    let mut choices = choices.clone();
                    choices.insert(step.key.clone(), answer);
                    choices
                })),
            }
        }
        Ok(complete)
    }
}

/// Every answer to a question.
fn answers(step: &Step<'_>) -> Vec<Choice> {
    let values: Vec<String> = step.options.iter().map(|o| o.value.clone()).collect();
    match step.question.kind {
        QuestionKind::One => values.into_iter().map(Choice::One).collect(),
        QuestionKind::Names => vec![
            step.default.clone(),
            Choice::Many(vec!["first".to_owned(), "second".to_owned()]),
        ],
        QuestionKind::Several => (0..1_usize << values.len())
            .map(|set| {
                Choice::Many(
                    values
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| set & (1 << index) != 0)
                        .map(|(_, value)| value.clone())
                        .collect(),
                )
            })
            .filter(|set| check(step, set).is_ok())
            .collect(),
    }
}
