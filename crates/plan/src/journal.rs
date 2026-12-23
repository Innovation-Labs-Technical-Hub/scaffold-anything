//! The list of steps of a change, written before the first one, and the way
//! back.
//!
//! Undoing does not trust the list alone: for each step it looks at what is
//! on disk. So it works from any moment at which the process was killed, also
//! in the middle of an earlier undo.

use std::fs;
use std::path::{Path, PathBuf};

use scaffold_tree::TreePath;
use serde::{Deserialize, Serialize};

use crate::disk::{self, Found};
use crate::staging::Staging;
use crate::{PlanError, record};

const SCHEMA: u32 = 1;

/// One file to change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Step {
    pub(crate) path: TreePath,
    /// The hash of the file that is there and is moved away.
    pub(crate) had: Option<String>,
    /// The hash of the file that is put there.
    pub(crate) wrote: Option<String>,
}

/// Every step of a change, and the directories it creates.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Journal {
    pub(crate) steps: Vec<Step>,
    /// Outermost first.
    pub(crate) directories: Vec<TreePath>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    schema: u32,
    #[serde(default)]
    directories: Vec<String>,
    #[serde(default)]
    step: Vec<StoredStep>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredStep {
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    had: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wrote: Option<String>,
}

impl Journal {
    pub(crate) fn to_text(&self) -> String {
        let stored = Stored {
            schema: SCHEMA,
            directories: self
                .directories
                .iter()
                .map(|path| path.as_str().to_owned())
                .collect(),
            step: self
                .steps
                .iter()
                .map(|step| StoredStep {
                    path: step.path.as_str().to_owned(),
                    had: step.had.clone(),
                    wrote: step.wrote.clone(),
                })
                .collect(),
        };
        // Texts and a number always have a TOML form.
        toml::to_string(&stored).unwrap_or_default()
    }

    fn parse(text: &str) -> Result<Self, String> {
        let stored: Stored = toml::from_str(text).map_err(|e| e.message().to_owned())?;
        if stored.schema != SCHEMA {
            return Err(format!("it has the unknown format {}", stored.schema));
        }
        let path = |text: &str| TreePath::new(text).map_err(|error| error.to_string());
        let mut journal = Self::default();
        for directory in &stored.directories {
            journal.directories.push(path(directory)?);
        }
        for step in stored.step {
            for hash in [&step.had, &step.wrote].into_iter().flatten() {
                if !record::is_hash(hash) {
                    return Err(format!("`{}` has no valid hash", step.path));
                }
            }
            journal.steps.push(Step {
                path: path(&step.path)?,
                had: step.had,
                wrote: step.wrote,
            });
        }
        Ok(journal)
    }
}

/// Puts every file back. Returns those that somebody changed again since the
/// run was killed; they are kept, and what they replaced is saved next to them
/// unless it was the tool's own output.
pub(crate) fn undo(root: &Path, staging: &Staging) -> Result<Vec<PathBuf>, PlanError> {
    let file = staging.journal();
    let text = fs::read_to_string(&file).map_err(PlanError::io("read", &file))?;
    let journal = Journal::parse(&text).map_err(|reason| PlanError::BadState { file, reason })?;
    let mut kept = Vec::new();
    for (index, step) in journal.steps.iter().enumerate().rev() {
        disk::refuse_links(root, &step.path)?;
        let old = staging.old_files().join(index.to_string());
        if !undo_step(root, step, &old)? {
            kept.push(step.path.under(root));
        }
    }
    for directory in journal.directories.iter().rev() {
        // Only an empty directory is removed; anything else is somebody's.
        let _ = fs::remove_dir(directory.under(root));
    }
    disk::remove_file(&staging.journal())?;
    kept.reverse();
    Ok(kept)
}

/// Undoes one step. Returns false when the file is kept as it is now.
fn undo_step(root: &Path, step: &Step, old: &Path) -> Result<bool, PlanError> {
    let path = step.path.under(root);
    let now = disk::look(&path)?;
    let is_ours = matches!((&now, &step.wrote), (Found::File(now), Some(wrote)) if now == wrote);
    let Found::File(saved) = disk::look(old)? else {
        // Nothing was moved away: a new file, or a step that never began.
        if step.had.is_none() && is_ours {
            disk::remove_file(&path)?;
        }
        return Ok(step.had.is_some() || is_ours || now == Found::Nothing);
    };
    if now == Found::File(saved.clone()) {
        disk::remove_file(old)?;
        return Ok(true);
    }
    if is_ours {
        disk::remove_file(&path)?;
    }
    if is_ours || now == Found::Nothing {
        if let Some(parent) = path.parent() {
            disk::create_dirs(parent)?;
        }
        disk::place(old, &path)?;
        return Ok(true);
    }
    if step.had.as_ref() != Some(&saved) {
        let beside = free_name(root, &step.path, ".scaffold-old", &saved)?;
        disk::place(old, &beside.path.under(root))?;
    }
    Ok(false)
}

/// A path next to a file for another version of it.
pub(crate) struct Beside {
    pub(crate) path: TreePath,
    /// Whether that version is already there.
    pub(crate) exists: bool,
}

/// The first name of `path` with `suffix`, and a number when needed, that is
/// free or already has the content `hash`.
pub(crate) fn free_name(
    root: &Path,
    path: &TreePath,
    suffix: &str,
    hash: &str,
) -> Result<Beside, PlanError> {
    let mut number = 1_u32;
    loop {
        let name = match number {
            1 => format!("{path}{suffix}"),
            _ => format!("{path}{suffix}.{number}"),
        };
        let candidate = TreePath::new(&name).map_err(PlanError::Path)?;
        let exists = match disk::look(&candidate.under(root))? {
            Found::Nothing => false,
            Found::File(there) if there == hash => true,
            _ => {
                number += 1;
                continue;
            }
        };
        return Ok(Beside {
            path: candidate,
            exists,
        });
    }
}
