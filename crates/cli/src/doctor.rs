use std::fs;
use std::path::Path;

use scaffold_agent_files::{check, shown};
use scaffold_plan::{Drift, PlanError, State, Target};

use crate::outcome::{Failure, Outcome};
use crate::report::line;
use crate::texts::{fill, text};
use crate::written::{agent_error, plan_error};

/// Reports the state of a project. Changes nothing.
pub(crate) fn run(directory: &Path) -> Result<Outcome, Failure> {
    let written = shown(directory);
    let path: &[(&str, &str)] = &[("path", &written)];
    let not_project = || Failure::Failed(fill("doctor.not_project", path));
    let target = Target::inspect(directory).map_err(|error| {
        // Errors name paths below the directory as the system knows it.
        let real = fs::canonicalize(directory).ok();
        match plan_error(error, real.as_deref()) {
            PlanError::NotEmpty { .. } => not_project(),
            error @ PlanError::BadState { .. } => {
                Failure::Failed(fill("doctor.state", &[("reason", &error.to_string())]))
            }
            error => error.into(),
        }
    })?;
    let project = match target.state() {
        State::Project(project) => project,
        State::Unfinished => {
            // A shell would take a path with a space for two arguments.
            let argument = if written.contains(char::is_whitespace) {
                format!("\"{written}\"")
            } else {
                written.clone()
            };
            let values = [path[0], ("argument", &argument)];
            line(&fill("doctor.unfinished", &values));
            return Ok(Outcome::NeedsAttention);
        }
        State::Missing | State::Empty | State::Repository => return Err(not_project()),
    };
    let drift = project
        .drift(target.path())
        .map_err(|error| plan_error(error, Some(target.path())))?;
    for (kind, label) in [
        (Drift::Edited, text("doctor.edited")),
        (Drift::Deleted, text("doctor.deleted")),
    ] {
        let files: Vec<_> = drift.iter().filter(|(_, drift)| *drift == kind).collect();
        if !files.is_empty() {
            line(&label);
            for (file, _) in files {
                line(&format!("  {file}"));
            }
        }
    }
    let findings = check(target.path())
        .map_err(|error| Failure::Failed(agent_error(error, target.path()).to_string()))?;
    if findings.is_empty() {
        line(&fill("doctor.healthy", path));
        return Ok(Outcome::Done);
    }
    line(&text("doctor.agents"));
    for finding in findings {
        line(&format!("  {finding}"));
    }
    line(&text("doctor.agents_fix"));
    Ok(Outcome::NeedsAttention)
}
