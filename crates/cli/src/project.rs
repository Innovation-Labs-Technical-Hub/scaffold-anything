//! From what was given to complete answers.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use scaffold_answers::{Answers, Choice, Given, Project, Slug, check_line};
use scaffold_compose::Engine;

use crate::outcome::Failure;
use crate::texts::fill;

/// Fills in what is missing: names from the directory, every other question
/// with its default.
pub(crate) fn complete(
    engine: &Engine,
    given: Given,
    directory: &Path,
) -> Result<Answers, Failure> {
    let name = match given.name {
        Some(name) => name,
        None => directory
            .file_name()
            .map(|name| name.to_string_lossy().trim().to_owned())
            .ok_or_else(|| Failure::Failed(fill("error.no_name", &[])))?,
    };
    check_line(&name)
        .map_err(|e| Failure::Failed(fill("error.name", &[("reason", &e.to_string())])))?;
    let slug = match given.slug {
        Some(slug) => slug,
        None => Slug::derive(&name)
            .map_err(|e| Failure::Failed(fill("error.slug", &[("reason", &e.to_string())])))?,
    };
    let answered = engine
        .questions()
        .resolve(&given.choices)
        .map_err(|error| Failure::Failed(error.to_string()))?;
    let choices = answered.into_iter().map(|a| (a.key, a.choice)).collect();
    Ok(Answers {
        project: Project {
            copyright_holder: given
                .copyright_holder
                .unwrap_or_else(|| default_holder(&name)),
            year: given.year.unwrap_or_else(this_year),
            name,
            slug,
        },
        choices,
    })
}

pub(crate) fn default_holder(name: &str) -> String {
    fill("ask.holder_default", &[("name", name)])
}

/// Whether these, read from the answers stored in the project, are the ones the
/// tool stored there. Their form belongs to the user: comments, line endings
/// and what a formatter does.
pub(crate) fn has_own_answers(project: &scaffold_plan::Project, stored: &Given) -> bool {
    project.is_written_answers(&project.answers)
        || stored
            .to_stored()
            .is_some_and(|text| project.is_written_answers(&text))
}

/// The keys for which both sides have a value and the values differ.
pub(crate) fn differences(given: &Given, stored: &Given) -> Vec<String> {
    fn differ<T: PartialEq>(given: Option<&T>, stored: Option<&T>) -> bool {
        given.is_some() && given != stored
    }
    let sorted =
        |choice: &Choice| -> BTreeSet<String> { choice.values().iter().cloned().collect() };
    let mut keys: Vec<String> = [
        (
            "project.name",
            differ(given.name.as_ref(), stored.name.as_ref()),
        ),
        (
            "project.slug",
            differ(given.slug.as_ref(), stored.slug.as_ref()),
        ),
        (
            "project.copyright_holder",
            differ(
                given.copyright_holder.as_ref(),
                stored.copyright_holder.as_ref(),
            ),
        ),
        (
            "project.year",
            differ(given.year.as_ref(), stored.year.as_ref()),
        ),
    ]
    .into_iter()
    .filter(|(_, differs)| *differs)
    .map(|(key, _)| key.to_owned())
    .collect();
    keys.extend(
        given
            .choices
            .iter()
            .filter(|(key, choice)| stored.choices.get(*key).map(sorted) != Some(sorted(choice)))
            .map(|(key, _)| key.clone()),
    );
    keys
}

/// The year for the copyright notice. It becomes an answer, so generating the
/// project again gives the same bytes in any year.
fn this_year() -> i64 {
    const DAY: u64 = 24 * 60 * 60;
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    year_of(i64::try_from(seconds / DAY).unwrap_or(0))
}

/// The year of a day counted from 1970-01-01. The calendar repeats every 400
/// years; a year is taken to begin in March, so that the leap day is its last.
fn year_of(day: i64) -> i64 {
    const DAYS_IN_400_YEARS: i64 = 146_097;
    let day = day + 719_468;
    let era = day.div_euclid(DAYS_IN_400_YEARS);
    let day = day.rem_euclid(DAYS_IN_400_YEARS);
    let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let day_of_year = day - (365 * year + year / 4 - year / 100);
    // From day 306 on it is January or February of the next year.
    era * 400 + year + i64::from(day_of_year >= 306)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_year_of_a_day() {
        for (day, year) in [
            (0, 1970),
            (364, 1970),
            (365, 1971),
            (11_016, 2000), // 2000-02-29
            (11_322, 2000), // 2000-12-31
            (11_323, 2001),
            (20_818, 2026), // 2026-12-31
            (20_819, 2027),
        ] {
            assert_eq!(year_of(day), year, "{day}");
        }
    }

    #[test]
    fn names_every_answer_that_differs() {
        let parse = |text: &str| Given::parse(text).expect("valid");
        let stored = parse(
            "schema = 1\nplatforms = [\"a\", \"b\"]\n[project]\nname = \"x\"\nyear = 2026\nlicense = \"mit\"\n",
        );
        let given = parse(
            "schema = 1\nplatforms = [\"b\", \"a\"]\nmore = \"x\"\n[project]\nyear = 2025\nlicense = \"apache-2.0\"\n",
        );
        assert_eq!(
            differences(&given, &stored),
            ["project.year", "more", "project.license"]
        );
        assert_eq!(differences(&stored, &stored), [""; 0]);
    }
}
