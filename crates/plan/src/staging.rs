use std::ffi::OsString;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

use crate::{PlanError, disk};

/// Ends the name of a directory that files are prepared in.
const SUFFIX: &str = ".scaffold-staging";

const LOCK: &str = "lock";
const NEW: &str = "new";
const OLD: &str = "old";
const JOURNAL: &str = "journal.toml";
const JOURNAL_DRAFT: &str = "journal.tmp";
const GITIGNORE: &str = ".gitignore";

/// Everything the tool puts into such a directory. If there is anything else,
/// it is not the tool's and is left alone.
const CONTENT: &[&str] = &[LOCK, NEW, OLD, JOURNAL, JOURNAL_DRAFT, GITIGNORE];

/// The directory in which one run prepares its files. It is locked while the
/// run is alive; the system releases the lock when the process ends, however
/// it ends.
#[derive(Debug)]
pub(crate) struct Staging {
    path: PathBuf,
    _lock: File,
}

/// The staging directory next to `target`, for creating it in one step.
pub(crate) fn beside(target: &Path) -> PathBuf {
    let mut name = OsString::from(".");
    name.push(target.file_name().unwrap_or_default());
    name.push(SUFFIX);
    target.with_file_name(name)
}

/// The staging directory in `target`, for changing it. It is always on the
/// same file system and needs no permission outside the project.
pub(crate) fn inside(target: &Path) -> PathBuf {
    target.join(SUFFIX)
}

/// Whether `path` is a staging directory with nothing foreign in it.
pub(crate) fn is_ours(path: &Path) -> bool {
    let is_directory = fs::symlink_metadata(path).is_ok_and(|about| about.is_dir());
    is_directory
        && fs::read_dir(path).is_ok_and(|mut entries| {
            entries
                .all(|entry| entry.is_ok_and(|e| CONTENT.iter().any(|name| e.file_name() == *name)))
        })
}

/// Whether a run was killed while it changed the directory.
pub(crate) fn has_journal(path: &Path) -> bool {
    is_ours(path) && path.join(JOURNAL).is_file()
}

impl Staging {
    /// Creates the directory, or takes over one that a killed run left behind,
    /// and empties it.
    pub(crate) fn create(path: &Path) -> Result<Self, PlanError> {
        let staging = Self::open(path)?;
        if staging.journal().exists() {
            return Err(PlanError::Unfinished {
                directory: path.parent().unwrap_or(path).to_path_buf(),
            });
        }
        disk::remove_tree(&staging.new_files())?;
        disk::remove_tree(&staging.old_files())?;
        fs::write(path.join(GITIGNORE), "*\n")
            .and_then(|()| fs::create_dir(staging.new_files()))
            .and_then(|()| fs::create_dir(staging.old_files()))
            .map_err(|error| {
                staging.discard();
                PlanError::io("prepare files in", path)(error)
            })?;
        Ok(staging)
    }

    /// Locks the directory, creating it when there is none.
    pub(crate) fn open(path: &Path) -> Result<Self, PlanError> {
        loop {
            match fs::create_dir(path) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    if !is_ours(path) && path.symlink_metadata().is_ok() {
                        return Err(PlanError::ForeignStaging {
                            staging: path.to_path_buf(),
                        });
                    }
                }
                Err(error) => {
                    let parent = path.parent().unwrap_or(path);
                    return Err(PlanError::io("write into", parent)(error));
                }
            }
            let lock_path = path.join(LOCK);
            let lock = match OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(false)
                .open(&lock_path)
            {
                Ok(lock) => lock,
                // The run that owned the directory has just removed it.
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(PlanError::io("lock", &lock_path)(error)),
            };
            match lock.try_lock() {
                Ok(()) => {}
                Err(TryLockError::WouldBlock) => {
                    return Err(PlanError::Busy {
                        staging: path.to_path_buf(),
                    });
                }
                Err(TryLockError::Error(error)) => {
                    return Err(PlanError::io("lock", &lock_path)(error));
                }
            }
            // The file may have been removed between opening and locking it;
            // then the lock protects nothing.
            if is_at(&lock, &lock_path) {
                return Ok(Self {
                    path: path.to_path_buf(),
                    _lock: lock,
                });
            }
        }
    }

    pub(crate) fn new_files(&self) -> PathBuf {
        self.path.join(NEW)
    }

    pub(crate) fn old_files(&self) -> PathBuf {
        self.path.join(OLD)
    }

    pub(crate) fn journal(&self) -> PathBuf {
        self.path.join(JOURNAL)
    }

    /// Puts the journal in place in one step, so that it is complete or absent.
    pub(crate) fn write_journal(&self, text: &str) -> Result<(), PlanError> {
        let draft = self.path.join(JOURNAL_DRAFT);
        disk::remove_file(&draft)?;
        disk::write_new(&draft, text.as_bytes(), false)?;
        disk::rename(&draft, &self.journal())
    }

    /// Removes the directory. What cannot be removed is left for the next run,
    /// which takes it over: it holds nothing the project needs.
    pub(crate) fn discard(&self) {
        // The journal goes first: without it nothing is ever put back.
        let done = disk::remove_file(&self.journal())
            .and_then(|()| disk::remove_tree(&self.new_files()))
            .and_then(|()| disk::remove_tree(&self.old_files()));
        if done.is_ok() {
            for name in [JOURNAL_DRAFT, GITIGNORE, LOCK] {
                let _ = disk::remove_file(&self.path.join(name));
            }
            let _ = fs::remove_dir(&self.path);
        }
    }
}

#[cfg(unix)]
fn is_at(file: &File, path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    match (file.metadata(), fs::symlink_metadata(path)) {
        (Ok(a), Ok(b)) => (a.dev(), a.ino()) == (b.dev(), b.ino()),
        _ => false,
    }
}

/// Other platforms do not remove a file that another process has open.
#[cfg(not(unix))]
fn is_at(_: &File, path: &Path) -> bool {
    path.exists()
}
