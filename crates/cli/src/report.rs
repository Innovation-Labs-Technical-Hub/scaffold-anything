//! What the command prints outside of questions. Results go to the standard
//! output, errors and notes to the error output.

use std::collections::BTreeMap;
use std::io::{self, Write as _};
use std::path::PathBuf;

use scaffold_answers::Answers;
use scaffold_compose::Engine;
use scaffold_plan::{Change, Entry, Plan, State};

use crate::outcome::Failure;
use crate::texts::{fill, text};

/// Prints one text. A closed output, as with `| head`, is no reason to stop.
pub(crate) fn line(text: &str) {
    let _ = writeln!(io::stdout(), "{}", printable(text));
}

pub(crate) fn note(text: &str) {
    let _ = writeln!(io::stderr(), "{}", printable(text));
}

/// Shows control characters instead of sending them to the terminal, where
/// one from an answers file or a file name could change what is on the screen.
fn printable(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() && c != '\n' {
            shown.extend(c.escape_debug());
        } else {
            shown.push(c);
        }
    }
    shown
}

pub(crate) fn error(failure: &Failure) {
    note(&match failure {
        Failure::Usage(reason) | Failure::Failed(reason) => {
            fill("error.prefix", &[("reason", reason)])
        }
        Failure::Cancelled => text("error.cancelled"),
        Failure::Stopped => text("error.stopped"),
    });
}

/// Prints every answer, also those nobody was asked for.
pub(crate) fn answers(engine: &Engine, answers: &Answers, plan: &Plan) -> Result<(), Failure> {
    let project = &answers.project;
    let copyright = format!("{} {}", project.year, project.copyright_holder);
    let directory = plan.target().path().display().to_string();
    let mut rows = vec![
        (text("review.name"), project.name.clone()),
        (text("review.slug"), project.slug.to_string()),
        (text("review.directory"), directory),
        (text("review.copyright"), copyright),
    ];
    rows.extend(
        engine
            .describe(answers)
            .map_err(|error| Failure::Failed(error.to_string()))?,
    );
    line(&text("review.title"));
    for (label, value) in rows {
        line(&format!("  {label}: {value}"));
    }
    if let Some(repository) = plan.target().enclosing_repository() {
        let path = repository.display().to_string();
        line(&fill("review.repository", &[("path", &path)]));
    }
    line("");
    Ok(())
}

/// Prints the plan. For a new project every file is new, so its directories
/// are enough unless `in_full` asks for each file.
pub(crate) fn plan(plan: &Plan, in_full: bool) {
    let path = plan.target().path().display().to_string();
    line(&fill("plan.title", &[("path", &path)]));
    let is_project = matches!(plan.target().state(), State::Project(_));
    if is_project || in_full {
        // What needs attention comes last, where it is read.
        for (change, label) in [
            (Change::Unchanged, text("plan.unchanged")),
            (Change::Create, text("plan.create")),
            (Change::Update, text("plan.update")),
            (Change::Remove, text("plan.remove")),
            (Change::Orphan, text("plan.orphan")),
            (Change::Conflict, text("plan.conflict")),
        ] {
            group(plan, change, &label);
        }
    } else {
        line(&format!(
            "{} ({})",
            text("plan.create"),
            plan.entries().len()
        ));
        let mut tops: BTreeMap<String, usize> = BTreeMap::new();
        for entry in plan.entries() {
            let path = entry.path.as_str();
            let top = path.split_once('/').map(|(top, _)| format!("{top}/"));
            *tops
                .entry(top.unwrap_or_else(|| path.to_owned()))
                .or_default() += 1;
        }
        for (path, count) in tops {
            if path.ends_with('/') {
                let count = count.to_string();
                line(&fill("plan.top", &[("path", &path), ("count", &count)]));
            } else {
                line(&format!("  {path}"));
            }
        }
    }
    line("");
}

fn group(plan: &Plan, change: Change, label: &str) {
    let entries: Vec<&Entry> = plan
        .entries()
        .iter()
        .filter(|entry| entry.change == change)
        .collect();
    if entries.is_empty() {
        return;
    }
    line(&format!("{label} ({})", entries.len()));
    for entry in entries {
        let path = entry.path.as_str();
        line(&match &entry.new_version {
            None => format!("  {path}"),
            Some(new) => format!(
                "  {}",
                fill("plan.new_version", &[("path", path), ("new", new.as_str())])
            ),
        });
    }
}

/// Says, before anything is written, which lock files the project will miss.
pub(crate) fn lock_files_left_out(engine: &Engine, plan: &Plan) {
    for file in missing_lock_files(engine, plan) {
        line(&fill("review.no_lock_file", &[("file", &file)]));
        line("");
    }
}

/// Says, after the writing, what to do about the lock files it misses.
pub(crate) fn lock_files_to_make(engine: &Engine, plan: &Plan) {
    for file in missing_lock_files(engine, plan) {
        line(&fill("done.no_lock_file", &[("file", &file)]));
        line("");
    }
}

fn missing_lock_files(engine: &Engine, plan: &Plan) -> Vec<String> {
    engine.missing_lock_files(|name| plan.entries().iter().any(|e| e.path.as_str() == name))
}

/// Says that an earlier run was undone, and what was not touched by that.
pub(crate) fn restored(path: &str, kept: &[PathBuf]) {
    note(&fill("done.restored", &[("path", path)]));
    if !kept.is_empty() {
        let files: Vec<String> = kept.iter().map(|k| k.display().to_string()).collect();
        note(&fill("done.restored_kept", &[("files", &files.join(", "))]));
    }
}
