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

/// Whether the file at `path` is a journal the tool wrote.
pub(crate) fn is_one(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|text| Journal::parse(&text).is_ok())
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
        let name = index.to_string();
        let old = staging.old_files().join(&name);
        if !undo_step(root, step, &old, &staging.new_files().join(&name))? {
            kept.push(step.path.under(root));
        }
    }
    for directory in journal.directories.iter().rev() {
        // Only an empty directory is removed; anything else is somebody's.
        if disk::refuse_links(root, directory).is_ok() {
            let _ = fs::remove_dir(directory.under(root));
        }
    }
    disk::remove_file(&staging.journal())?;
    kept.reverse();
    Ok(kept)
}

/// Undoes one step. Returns false when the file is kept as it is now.
fn undo_step(root: &Path, step: &Step, old: &Path, new: &Path) -> Result<bool, PlanError> {
    let path = step.path.under(root);
    let now = disk::look(&path)?;
    // The same content is not enough: another run can have written it.
    let is_ours = matches!((&now, &step.wrote), (Found::File(now), Some(wrote)) if now == wrote)
        && was_placed(new, &path)?;
    let saved = match disk::look(old)? {
        Found::Nothing => {
            // Nothing was moved away: a new file, or a step that never began.
            if step.had.is_none() && is_ours {
                disk::remove_file(&path)?;
            }
            return Ok(step.had.is_some() || is_ours || now == Found::Nothing);
        }
        Found::File(saved) => Some(saved),
        // Somebody put a directory or a link there just before it was moved.
        Found::Directory | Found::Other => None,
    };
    if saved.is_some() && now == saved.clone().map_or(Found::Nothing, Found::File) {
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
    if step.had != saved || saved.is_none() {
        let hash = saved.unwrap_or_default();
        let beside = free_name(root, &step.path, ".scaffold-old", &hash)?;
        disk::place(old, &beside.path.under(root))?;
    }
    Ok(false)
}

/// Whether the run put its new file at `path`. It does so by a link, and then
/// removes the prepared one.
fn was_placed(new: &Path, path: &Path) -> Result<bool, PlanError> {
    Ok(disk::look(new)? == Found::Nothing
        || disk::are_one_file(new, path).map_err(PlanError::io("look at", path))?)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disk::hash;
    use crate::staging;

    /// A step that had moved away what is at `README.md`, but not placed the
    /// new file yet.
    fn moved_away(now: Option<&str>, put: impl Fn(&Path)) -> (tempfile::TempDir, Vec<PathBuf>) {
        let space = tempfile::tempdir().expect("a directory");
        let staging = Staging::create(&staging::inside(space.path())).expect("created");
        let journal = Journal {
            steps: vec![Step {
                path: TreePath::new("README.md").expect("valid"),
                had: Some(hash(b"one")),
                wrote: Some(hash(b"two")),
            }],
            directories: Vec::new(),
        };
        staging.write_journal(&journal.to_text()).expect("written");
        put(&staging.old_files().join("0"));
        if now != Some("two") {
            fs::write(staging.new_files().join("0"), "two").expect("written");
        }
        if let Some(now) = now {
            fs::write(space.path().join("README.md"), now).expect("written");
        }
        let kept = undo(space.path(), &staging).expect("undone");
        staging.discard();
        (space, kept)
    }

    fn directory(path: &Path) {
        fs::create_dir(path).expect("created");
        fs::write(path.join("thesis.txt"), "years of work").expect("written");
    }

    #[test]
    fn a_directory_put_there_at_the_last_moment_comes_back() {
        for now in [None, Some("two")] {
            let (space, kept) = moved_away(now, directory);
            assert_eq!(kept.len(), 0);
            let thesis = space.path().join("README.md/thesis.txt");
            assert_eq!(fs::read(thesis).expect("restored"), b"years of work");
        }
        let (space, kept) = moved_away(Some("newer"), directory);
        assert_eq!(kept, [space.path().join("README.md")]);
        let thesis = space.path().join("README.md.scaffold-old/thesis.txt");
        assert_eq!(fs::read(thesis).expect("saved"), b"years of work");
    }

    #[test]
    fn a_file_of_another_run_with_the_same_content_is_kept() {
        let space = tempfile::tempdir().expect("a directory");
        let staging = Staging::create(&staging::inside(space.path())).expect("created");
        let journal = Journal {
            steps: vec![Step {
                path: TreePath::new("README.md").expect("valid"),
                had: None,
                wrote: Some(hash(b"two")),
            }],
            directories: Vec::new(),
        };
        staging.write_journal(&journal.to_text()).expect("written");
        // Prepared, and never placed.
        fs::write(staging.new_files().join("0"), "two").expect("written");
        fs::write(space.path().join("README.md"), "two").expect("written");
        undo(space.path(), &staging).expect("undone");
        let there = fs::read(space.path().join("README.md")).expect("kept");
        assert_eq!(there, b"two");
    }

    #[test]
    fn a_new_file_placed_just_before_the_kill_is_removed() {
        let space = tempfile::tempdir().expect("a directory");
        let staging = Staging::create(&staging::inside(space.path())).expect("created");
        let journal = Journal {
            steps: vec![Step {
                path: TreePath::new("README.md").expect("valid"),
                had: None,
                wrote: Some(hash(b"two")),
            }],
            directories: Vec::new(),
        };
        staging.write_journal(&journal.to_text()).expect("written");
        // Placed by a link, and the prepared one is still there.
        let new = staging.new_files().join("0");
        fs::write(&new, "two").expect("written");
        fs::hard_link(&new, space.path().join("README.md")).expect("linked");
        undo(space.path(), &staging).expect("undone");
        assert!(!space.path().join("README.md").exists());
    }

    #[cfg(unix)] // Windows: needs symbolic links, which a user may not create there by default.
    #[test]
    fn a_directory_behind_a_link_is_not_removed() {
        let space = tempfile::tempdir().expect("a directory");
        let root = space.path().join("demo");
        fs::create_dir_all(space.path().join("outside/empty")).expect("created");
        fs::create_dir(&root).expect("created");
        std::os::unix::fs::symlink("../outside", root.join("link")).expect("linked");
        let staging = Staging::create(&staging::inside(&root)).expect("created");
        let journal = Journal {
            steps: Vec::new(),
            directories: vec![TreePath::new("link/empty").expect("valid")],
        };
        staging.write_journal(&journal.to_text()).expect("written");
        undo(&root, &staging).expect("undone");
        assert!(space.path().join("outside/empty").is_dir());
    }

    #[cfg(unix)] // Windows: needs symbolic links, which a user may not create there by default.
    #[test]
    fn a_link_put_there_at_the_last_moment_comes_back() {
        let (space, _) = moved_away(None, |path| {
            std::os::unix::fs::symlink("elsewhere", path).expect("linked");
        });
        let link = fs::read_link(space.path().join("README.md")).expect("a link");
        assert_eq!(link, Path::new("elsewhere"));
    }
}
