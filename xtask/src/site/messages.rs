//! The messages the pages quote are those of the command, and every message a
//! user can meet has an entry or a reason why it has none.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use scaffold_plan::PlanError;

#[cfg(test)]
mod tests;

/// The sections of the message file whose texts are quoted or accounted for.
const QUOTED: [&str; 6] = ["ask", "review", "plan", "done", "error", "doctor"];
/// The sections that are help texts; `--help` and the exit codes show them.
const HELP: [&str; 3] = ["command", "hint", "exit"];
/// The page that has an entry for every message.
const PROBLEMS: &str = "help/problems.md";
/// The page that shows every message of `doctor`.
const DOCTOR: &str = "guides/doctor.md";

/// Messages without an entry on the page of problems, because they are not one.
const NOT_PROBLEMS: [&str; 24] = [
    "error.prefix",
    "ask.name",
    "ask.directory",
    "ask.slug",
    "ask.holder",
    "ask.holder_default",
    "review.title",
    "review.name",
    "review.slug",
    "review.directory",
    "review.copyright",
    "review.baseline", // Only when no stack is offered, which is not the case.
    "review.confirm",
    "review.create",
    "review.back",
    "review.cancel",
    "review.apply",
    "plan.title",
    "plan.top",
    "plan.unchanged",
    "plan.create",
    "plan.update",
    "plan.remove",
    "plan.new_version",
];
/// Messages that say a run or a check found nothing wrong.
const SUCCESS: [&str; 7] = [
    "done.created",
    "done.next",
    "done.updated",
    "done.nothing",
    "doctor.healthy",
    "doctor.edited",
    "doctor.deleted",
];

/// Refusals that are not in the message file, with the names they stand for.
fn refusals() -> BTreeMap<String, String> {
    let path = || PathBuf::from("{path}");
    [
        (
            "not_empty",
            PlanError::NotEmpty {
                directory: path(),
                entries: vec!["{files}".to_owned()],
                more: 0,
            },
        ),
        ("not_a_directory", PlanError::NotADirectory { path: path() }),
        ("busy", PlanError::Busy { staging: path() }),
        (
            "changed_meanwhile",
            PlanError::ChangedMeanwhile { path: path() },
        ),
        (
            "bad_state",
            PlanError::BadState {
                file: path(),
                reason: "{reason}".to_owned(),
            },
        ),
    ]
    .into_iter()
    .map(|(name, error)| (format!("refusal.{name}"), error.to_string()))
    .collect()
}

/// Every quoted message, by `section.key`.
fn messages(source: &str) -> Result<BTreeMap<String, String>, String> {
    let table: toml::Table = source.parse().map_err(|e| format!("messages: {e}"))?;
    let mut found = BTreeMap::new();
    for (section, value) in &table {
        if !QUOTED.contains(&section.as_str()) && !HELP.contains(&section.as_str()) {
            return Err(format!(
                "the messages have a section [{section}] that no page accounts for"
            ));
        }
        let Some(entries) = value
            .as_table()
            .filter(|_| QUOTED.contains(&section.as_str()))
        else {
            continue;
        };
        for (key, text) in entries {
            let text = text.as_str().unwrap_or_default();
            found.insert(format!("{section}.{key}"), text.to_owned());
        }
    }
    Ok(found)
}

/// Checks the pages, by path and text, against the message file.
pub fn check(source: &str, pages: &[(String, String)]) -> Result<(), Vec<String>> {
    let mut known = messages(source).map_err(|problem| vec![problem])?;
    known.extend(refusals());
    let mut problems = Vec::new();
    let mut quoted: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for (path, text) in pages {
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            let Some(name) = line
                .strip_prefix("<!-- message: ")
                .and_then(|rest| rest.strip_suffix(" -->"))
            else {
                continue;
            };
            quoted.entry(path).or_default().insert(name.to_owned());
            let Some(expected) = known.get(name) else {
                problems.push(format!("{path}: there is no message `{name}`"));
                continue;
            };
            if lines.next() != Some("```text") {
                problems.push(format!(
                    "{path}: `{name}` is not followed by its text block"
                ));
                continue;
            }
            let shown: Vec<&str> = lines.by_ref().take_while(|line| *line != "```").collect();
            if shown.join("\n") != *expected {
                problems.push(format!("{path}: `{name}` now says: {expected}"));
            }
        }
    }
    let without: BTreeSet<&str> = NOT_PROBLEMS.iter().chain(&SUCCESS).copied().collect();
    for name in &without {
        if !known.contains_key(*name) {
            problems.push(format!(
                "`{name}` is listed as needing no entry, and there is no such message"
            ));
        }
    }
    let empty = BTreeSet::new();
    for name in known.keys() {
        let has = |page: &str| quoted.get(page).unwrap_or(&empty).contains(name);
        let has_problem = without.contains(name.as_str()) || has(PROBLEMS);
        if !has_problem {
            problems.push(format!("{PROBLEMS} has no entry for `{name}`"));
        }
        if name.starts_with("doctor.") && !has(DOCTOR) {
            problems.push(format!("{DOCTOR} has no entry for `{name}`"));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}
