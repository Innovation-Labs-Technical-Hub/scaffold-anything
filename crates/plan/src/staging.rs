use std::ffi::OsString;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::{PlanError, disk, journal};

/// Ends the name of a directory that files are prepared in.
const SUFFIX: &str = ".scaffold-staging";

const LOCK: &str = "lock";
const NEW: &str = "new";
const OLD: &str = "old";
const JOURNAL: &str = "journal.toml";
const JOURNAL_DRAFT: &str = "journal.tmp";
const GITIGNORE: &str = ".gitignore";

/// Everything the tool puts into such a directory. Anything else in it is
/// somebody's and is never touched.
const CONTENT: &[&str] = &[LOCK, NEW, OLD, JOURNAL, JOURNAL_DRAFT, GITIGNORE];
const DIRECTORIES: &[&str] = &[NEW, OLD];

/// What the lock file says. A directory whose names only look like the tool's
/// does not have it.
const SIGNATURE: &str = "scaffold prepares files here and removes this directory itself.\n";

/// A run that ends can take the directory from under another one, and one that
/// only looks holds the lock for a moment. Waiting for that is short.
const ATTEMPTS: u32 = 50;
const PAUSE: Duration = Duration::from_millis(5);

/// The longest name file systems take, in bytes.
const NAME_MAX: usize = 255;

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
    let own = target.file_name().unwrap_or_default();
    let mut name = OsString::from(".");
    if own.len() + SUFFIX.len() < NAME_MAX {
        name.push(own);
    } else {
        name.push(&disk::hash(own.to_string_lossy().as_bytes())[..32]);
    }
    name.push(SUFFIX);
    target.with_file_name(name)
}

/// The staging directory in `target`, for changing it. It is always on the
/// same file system and needs no permission outside the project.
pub(crate) fn inside(target: &Path) -> PathBuf {
    target.join(SUFFIX)
}

/// Whether the tool may work in the directory at `path`: it made it itself, or
/// it is empty. A link is never followed, not even to look.
pub(crate) fn may_use(path: &Path) -> io::Result<bool> {
    if !fs::symlink_metadata(path)?.is_dir() {
        return Ok(false);
    }
    let mut known = Vec::new();
    let mut is_empty = true;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        is_empty = false;
        let Some(name) = CONTENT.iter().find(|name| entry.file_name() == **name) else {
            continue;
        };
        let kind = entry.file_type()?;
        let fits = if DIRECTORIES.contains(name) {
            kind.is_dir()
        } else {
            kind.is_file()
        };
        if !fits {
            return Ok(false);
        }
        known.push(*name);
    }
    if known.is_empty() {
        return Ok(is_empty);
    }
    if known.contains(&JOURNAL) {
        // Beside a target there is never one.
        if path.file_name().is_none_or(|name| name != SUFFIX) {
            return Ok(false);
        }
        // The way back matters more than a lock that somebody removed.
        if journal::is_one(&path.join(JOURNAL)) {
            return Ok(true);
        }
    }
    match fs::read(path.join(LOCK)) {
        // A run may have been killed before the signature was complete.
        Ok(text) => Ok(text == SIGNATURE.as_bytes()
            || (known == [LOCK] && SIGNATURE.as_bytes().starts_with(&text))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        // Windows does not let anybody read a file that is locked.
        Err(_) => Ok(cfg!(windows)),
    }
}

/// Whether there is nothing at `path` but what a run left behind.
fn is_leftover(path: &Path) -> bool {
    let is_known = |entry: io::Result<fs::DirEntry>| {
        entry.is_ok_and(|entry| CONTENT.iter().any(|name| entry.file_name() == **name))
    };
    may_use(path).unwrap_or(false)
        && fs::read_dir(path).is_ok_and(|mut entries| entries.all(is_known))
}

/// Whether a run was killed, or is busy, while it changed the directory. What
/// else is in there does not matter.
pub(crate) fn has_journal(path: &Path) -> bool {
    let is = |path: &Path, fits: fn(&fs::Metadata) -> bool| {
        fs::symlink_metadata(path).is_ok_and(|about| fits(&about))
    };
    is(path, fs::Metadata::is_dir) && is(&path.join(JOURNAL), fs::Metadata::is_file)
}

/// Whether a run that is alive holds the directory.
pub(crate) fn is_busy(path: &Path) -> bool {
    let path = path.join(LOCK);
    let is_file = fs::symlink_metadata(&path).is_ok_and(|about| about.is_file());
    is_file
        && File::open(&path)
            .is_ok_and(|lock| matches!(lock.try_lock_shared(), Err(TryLockError::WouldBlock)))
}

/// Removes what a run left behind that was killed after its work was done.
pub(crate) fn sweep(path: &Path) {
    // Fails unless it is an empty directory.
    let _ = fs::remove_dir(path);
    let is_left = path.join(LOCK).exists() && may_use(path).unwrap_or(false);
    if is_left
        && !has_journal(path)
        && let Ok(staging) = Staging::open(path)
        && !staging.journal().exists()
    {
        staging.discard();
    }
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
        let ignore = path.join(GITIGNORE);
        disk::remove_file(&ignore)?;
        if let Err(error) = disk::write_new(&ignore, b"*\n", false) {
            staging.discard();
            return Err(error);
        }
        fs::create_dir(staging.new_files())
            .and_then(|()| fs::create_dir(staging.old_files()))
            .map_err(|error| {
                staging.discard();
                PlanError::io("prepare files in", path)(error)
            })?;
        Ok(staging)
    }

    /// Locks the directory, creating it when there is none.
    pub(crate) fn open(path: &Path) -> Result<Self, PlanError> {
        let mut is_foreign = false;
        for attempt in 0..ATTEMPTS {
            if attempt > 0 {
                std::thread::sleep(PAUSE);
            }
            let is_new = match fs::create_dir(path) {
                Ok(()) => true,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    match may_use(path) {
                        Ok(may_use) => is_foreign = !may_use,
                        Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                        Err(error) => return Err(PlanError::io("look at", path)(error)),
                    }
                    if is_foreign {
                        continue;
                    }
                    false
                }
                Err(error) => {
                    let parent = path.parent().unwrap_or(path);
                    return Err(PlanError::io("write into", parent)(error));
                }
            };
            let lock = lock(path).inspect_err(|_| {
                if is_new {
                    // Fails when another run is in there already.
                    let _ = fs::remove_dir(path);
                }
            })?;
            let Some(lock) = lock else { continue };
            let staging = Self {
                path: path.to_path_buf(),
                _lock: lock,
            };
            if !is_new && !staging.has_our_owner()? {
                return Err(PlanError::OtherOwner {
                    staging: path.to_path_buf(),
                });
            }
            return Ok(staging);
        }
        let staging = path.to_path_buf();
        Err(if is_foreign {
            PlanError::ForeignStaging { staging }
        } else {
            PlanError::Busy { staging }
        })
    }

    /// Whether the directory belongs to whoever runs this. Somebody else could
    /// exchange the files in it.
    fn has_our_owner(&self) -> Result<bool, PlanError> {
        let probe = self.path.join(JOURNAL_DRAFT);
        disk::remove_file(&probe)?;
        if let Err(error) = disk::write_new(&probe, b"", false) {
            // A full disk must not keep anybody from getting files back.
            let is_full = matches!(
                error.kind(),
                Some(io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded)
            );
            return if is_full { Ok(true) } else { Err(error) };
        }
        let ours = disk::have_one_owner(&probe, &self.path);
        disk::remove_file(&probe)?;
        ours.map_err(PlanError::io("look at", &self.path))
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
            for name in [JOURNAL_DRAFT, GITIGNORE] {
                let _ = disk::remove_file(&self.path.join(name));
            }
            // With a file of somebody else in it the directory stays, and the
            // lock says that the tool may use it again.
            if is_leftover(&self.path) {
                let _ = disk::remove_file(&self.path.join(LOCK));
                let _ = fs::remove_dir(&self.path);
            }
        }
    }
}

/// Takes the lock and signs it. Returns `None` when another run has it or has
/// just removed it.
fn lock(directory: &Path) -> Result<Option<File>, PlanError> {
    let path = directory.join(LOCK);
    let mut options = OpenOptions::new();
    options.write(true);
    let created = options.clone().create_new(true).open(&path);
    let is_new = created.is_ok();
    let opened = match created {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => options.open(&path),
        result => result,
    };
    let mut lock = match opened {
        Ok(lock) => lock,
        // The run that owned the directory has just removed it.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(PlanError::io("lock", &path)(error)),
    };
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Error(error)) => {
            if is_new {
                let _ = fs::remove_file(&path);
            }
            return Err(PlanError::io("lock", &path)(error));
        }
    }
    // The file may have been removed, or a link put there, since it was
    // opened; then the lock protects nothing. Nothing was written so far.
    if !is_at(&lock, &path) {
        return Ok(None);
    }
    let signed = lock.metadata().and_then(|about| {
        if about.len() < SIGNATURE.len() as u64 {
            lock.write_all(SIGNATURE.as_bytes())?;
        }
        Ok(())
    });
    signed.map_err(|error| {
        let _ = fs::remove_file(&path);
        PlanError::io("write", &path)(error)
    })?;
    Ok(Some(lock))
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
