//! The paths in errors, as `scaffold doctor` writes them: what lies in the
//! project from the project directory, everything else as it is, and each with
//! one kind of separator.

use std::path::{Path, PathBuf};

use scaffold_agent_files::{Error, shown};
use scaffold_plan::PlanError;

fn path(path: &Path, project: Option<&Path>) -> PathBuf {
    let inside = project
        .and_then(|project| path.strip_prefix(project).ok())
        .filter(|inside| !inside.as_os_str().is_empty());
    PathBuf::from(shown(inside.unwrap_or(path)))
}

/// The error of looking at `project`, with its paths written that way. It
/// covers what [`scaffold_plan::Target::inspect`] and the look for changed
/// files can fail with.
pub(crate) fn plan_error(error: PlanError, project: Option<&Path>) -> PlanError {
    let written = |found: PathBuf| path(&found, project);
    match error {
        PlanError::NotADirectory { path } => PlanError::NotADirectory {
            path: written(path),
        },
        PlanError::DanglingLink { path } => PlanError::DanglingLink {
            path: written(path),
        },
        // A name as it was typed, which can start with a drive.
        PlanError::Name { name, problem } if cfg!(windows) => PlanError::Name {
            name: name.replace('/', "\\"),
            problem,
        },
        PlanError::BadState { file, reason } => PlanError::BadState {
            file: written(file),
            reason,
        },
        PlanError::Busy { staging } => PlanError::Busy {
            staging: written(staging),
        },
        PlanError::ForeignStaging { staging } => PlanError::ForeignStaging {
            staging: written(staging),
        },
        PlanError::Io {
            action,
            path,
            source,
        } => PlanError::Io {
            action,
            path: written(path),
            source,
        },
        other => other,
    }
}

/// The error of checking the agent files, likewise.
pub(crate) fn agent_error(error: Error, project: &Path) -> Error {
    match error {
        Error::Io {
            path: found,
            source,
        } => Error::Io {
            path: path(&found, Some(project)),
            source,
        },
        other @ Error::InvalidSource { .. } => other,
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;

    /// A full path of this platform, made of these names.
    fn full(names: &[&str]) -> PathBuf {
        let root = if cfg!(windows) { r"\\?\C:\" } else { "/" };
        let mut path = PathBuf::from(root);
        path.extend(names);
        path
    }

    /// Scenario: project-check: Error that names a file of the project
    #[test]
    fn errors_name_what_lies_in_the_project_from_its_directory() {
        let project = full(&["p"]);
        let inside = || full(&["p", "a", "b"]);
        let errors = [
            PlanError::NotADirectory { path: inside() },
            PlanError::DanglingLink { path: inside() },
            PlanError::BadState {
                file: inside(),
                reason: "why".to_owned(),
            },
            PlanError::Busy { staging: inside() },
            PlanError::ForeignStaging { staging: inside() },
            PlanError::Io {
                action: "read",
                path: inside(),
                source: io::Error::other("refused"),
            },
        ];
        for error in errors {
            let said = plan_error(error, Some(&project)).to_string();
            assert!(said.contains("a/b"), "{said}");
            assert!(!said.contains(&scaffold_tree::written(&project)), "{said}");
        }
    }

    /// Scenario: project-check: Directory given in full
    #[test]
    fn the_project_directory_and_paths_outside_it_stay_full() {
        let project = full(&["p"]);
        for outside in [project.clone(), full(&["q", "a"])] {
            let error = PlanError::NotADirectory {
                path: outside.clone(),
            };
            let said = plan_error(error, Some(&project)).to_string();
            assert!(
                said.starts_with(&scaffold_tree::written(&outside)),
                "{said}"
            );
        }
    }
}
