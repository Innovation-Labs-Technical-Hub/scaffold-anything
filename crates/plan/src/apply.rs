use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use scaffold_tree::TreePath;

use crate::disk::{self, Found, hash};
use crate::journal::{self, Journal, Step};
use crate::plan::Write;
use crate::staging::{self, Staging};
use crate::{Plan, PlanError, State};

impl Plan {
    /// Writes what the plan says, all of it or nothing. `go_on` is asked
    /// before every file; when it says no, the target is left as it was.
    ///
    /// # Errors
    ///
    /// Fails when the system refuses, something changed since the plan was
    /// made, another run is writing here, or `go_on` said no. The target is
    /// then as it was, unless the error is [`PlanError::NotUndone`].
    pub fn apply(&self, go_on: &dyn Fn() -> bool) -> Result<(), PlanError> {
        let root = &self.target.root;
        if let State::Project(_) = self.target.state() {
            // A run that created this can have been killed at its very end.
            for directory in root.ancestors().filter(|d| d.file_name().is_some()) {
                staging::sweep(&staging::beside(directory));
            }
        }
        if self.is_empty() {
            staging::sweep(&staging::inside(root));
            return Ok(());
        }
        match self.target.state() {
            State::Missing => self.create(go_on),
            State::Empty if self.is_replaceable() => match self.create(go_on) {
                // The parent is closed to us, or the directory is a mount.
                // Its content can be written all the same.
                Err(error) if cannot_replace(&error) => self.change(go_on),
                result => result,
            },
            _ => self.change(go_on),
        }
    }

    /// Whether an empty target can be replaced by a finished directory: nobody
    /// is in it, and no killed run left its preparations there.
    fn is_replaceable(&self) -> bool {
        let root = &self.target.root;
        !stands_in(root) && !staging::inside(root).exists()
    }

    /// Writes the whole project elsewhere and renames it into place, which the
    /// system does completely or not at all.
    fn create(&self, go_on: &dyn Fn() -> bool) -> Result<(), PlanError> {
        let outermost = &self.target.outermost;
        let staging = Staging::create(&staging::beside(outermost))?;
        let result = self.create_in(&staging, go_on);
        staging.discard();
        result
    }

    fn create_in(&self, staging: &Staging, go_on: &dyn Fn() -> bool) -> Result<(), PlanError> {
        let outermost = &self.target.outermost;
        let new = staging.new_files();
        let mut root = new.clone();
        root.extend(
            self.target
                .root
                .strip_prefix(outermost)
                .unwrap_or(Path::new("")),
        );
        if let State::Empty = self.target.state() {
            // The new directory takes the place of this one, so it is as open
            // or closed as this one was.
            let permissions = fs::metadata(outermost)
                .map_err(PlanError::io("look at", outermost))?
                .permissions();
            if permissions.readonly() {
                return Err(PlanError::io("write into", outermost)(
                    ErrorKind::PermissionDenied.into(),
                ));
            }
            let is_alike = disk::have_one_owner(&new, outermost)
                .and_then(|owner| Ok(owner && disk::have_one_group(&new, outermost)?))
                .map_err(PlanError::io("look at", outermost))?;
            if !is_alike {
                // Only the directory itself keeps its owner and group.
                return Err(PlanError::io("replace", outermost)(
                    ErrorKind::PermissionDenied.into(),
                ));
            }
            fs::set_permissions(&new, permissions).map_err(PlanError::io("prepare", &new))?;
        }
        for write in &self.writes {
            check(go_on)?;
            let path = write.path.under(&root);
            if let Some(parent) = path.parent() {
                disk::create_dirs(parent)?;
            }
            if let Some(file) = &write.file {
                disk::write_new(&path, &file.bytes, file.executable)?;
            }
        }
        check(go_on)?;
        if cfg!(windows) && matches!(self.target.state(), State::Empty) {
            // Windows does not rename onto a directory. This removes it only
            // while it is empty.
            fs::remove_dir(outermost).map_err(PlanError::io("replace", outermost))?;
        }
        fs::rename(&new, outermost).map_err(|error| match error.kind() {
            ErrorKind::DirectoryNotEmpty | ErrorKind::AlreadyExists | ErrorKind::NotADirectory => {
                PlanError::ChangedMeanwhile {
                    path: outermost.clone(),
                }
            }
            _ => PlanError::io("create", outermost)(error),
        })
    }

    /// Changes the directory file by file, with a journal to undo it.
    fn change(&self, go_on: &dyn Fn() -> bool) -> Result<(), PlanError> {
        let staging = Staging::create(&staging::inside(&self.target.root))?;
        let prepared = self.prepare(&staging, go_on);
        let Ok(journal) = prepared else {
            staging.discard();
            return prepared.map(|_| ());
        };
        match self.replace(&journal, &staging, go_on) {
            Ok(()) => {
                staging.discard();
                self.remove_empty_directories();
                Ok(())
            }
            Err(cause) => match journal::undo(&self.target.root, &staging) {
                Ok(_) => {
                    staging.discard();
                    Err(cause)
                }
                Err(undo) => Err(PlanError::NotUndone {
                    cause: Box::new(cause),
                    undo: Box::new(undo),
                }),
            },
        }
    }

    /// Writes the new files into the staging directory, then the journal. The
    /// project is not touched. From here on no other run can change it.
    fn prepare(&self, staging: &Staging, go_on: &dyn Fn() -> bool) -> Result<Journal, PlanError> {
        self.check_seen()?;
        let root = &self.target.root;
        let mut journal = Journal::default();
        let mut seen = BTreeSet::new();
        for (index, write) in self.writes.iter().enumerate() {
            check(go_on)?;
            disk::refuse_links(root, &write.path)?;
            if let Some(file) = &write.file {
                let new = staging.new_files().join(index.to_string());
                disk::write_new(&new, &file.bytes, file.executable)?;
                for directory in write.path.directories() {
                    let directory = TreePath::new(directory).map_err(PlanError::Path)?;
                    let is_new = !directory.under(root).exists();
                    if seen.insert(directory.clone()) && is_new {
                        journal.directories.push(directory);
                    }
                }
            }
            journal.steps.push(Step {
                path: write.path.clone(),
                had: write.had.clone(),
                wrote: write.file.as_ref().map(|file| hash(&file.bytes)),
            });
        }
        check(go_on)?;
        staging.write_journal(&journal.to_text())?;
        Ok(journal)
    }

    fn replace(
        &self,
        journal: &Journal,
        staging: &Staging,
        go_on: &dyn Fn() -> bool,
    ) -> Result<(), PlanError> {
        let root = &self.target.root;
        for (index, step) in journal.steps.iter().enumerate() {
            check(go_on)?;
            disk::refuse_links(root, &step.path)?;
            let path = step.path.under(root);
            let name = index.to_string();
            let new = staging.new_files().join(&name);
            if let Some(had) = &step.had {
                let old = staging.old_files().join(&name);
                move_away(&path, &old, had)?;
                if let Some(file) = &self.writes[index].file {
                    disk::keep_permissions(&old, &new, file.executable)?;
                }
                check(go_on)?;
            }
            if step.wrote.is_some() {
                if let Some(parent) = path.parent() {
                    disk::create_dirs(parent)?;
                }
                disk::place(&new, &path)?;
            }
        }
        check(go_on)?;
        // From here on the change is final: nothing puts the old files back.
        disk::remove_file(&staging.journal())
    }

    /// Removes the directories that the removed files leave empty.
    fn remove_empty_directories(&self) {
        let removed = |write: &&Write| write.file.is_none();
        for write in self.writes.iter().filter(removed) {
            let directories: Vec<&str> = write.path.directories().collect();
            for directory in directories.into_iter().rev() {
                let mut path = self.target.root.clone();
                path.extend(directory.split('/'));
                if fs::remove_dir(&path).is_err() {
                    break;
                }
            }
        }
    }
}

/// Moves a file out of the project, and makes sure it is the one planned for.
fn move_away(path: &Path, old: &Path, had: &str) -> Result<(), PlanError> {
    let changed = || PlanError::ChangedMeanwhile {
        path: path.to_path_buf(),
    };
    match disk::look(path)? {
        Found::File(now) if now == had => {}
        _ => return Err(changed()),
    }
    fs::rename(path, old).map_err(PlanError::io("replace", path))?;
    // It may have changed between looking and moving.
    match disk::look(old)? {
        Found::File(now) if now == had => Ok(()),
        _ => Err(changed()),
    }
}

fn check(go_on: &dyn Fn() -> bool) -> Result<(), PlanError> {
    if go_on() {
        Ok(())
    } else {
        Err(PlanError::Interrupted)
    }
}

/// Whether this process was started in the directory. Replacing it would leave
/// the user's shell in a directory that no longer exists.
fn stands_in(directory: &Path) -> bool {
    let here: Option<PathBuf> = std::env::current_dir()
        .and_then(|here| here.canonicalize())
        .ok();
    here.is_none_or(|here| here.starts_with(directory))
}

fn cannot_replace(error: &PlanError) -> bool {
    matches!(
        error.kind(),
        Some(
            ErrorKind::PermissionDenied
                | ErrorKind::ReadOnlyFilesystem
                | ErrorKind::CrossesDevices
                | ErrorKind::ResourceBusy
        )
    )
}
