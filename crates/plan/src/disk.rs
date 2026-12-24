//! The few things done to files, each with an error that names the path.

use std::fs;
use std::io::{self, Write as _};
use std::path::Path;

use scaffold_tree::TreePath;
use sha2::{Digest, Sha256};

use crate::PlanError;

/// What is at a path, without following a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Found {
    Nothing,
    /// A regular file with this hash.
    File(String),
    Directory,
    /// A link, or something that is neither file nor directory.
    Other,
}

/// The SHA-256 of `bytes` as lowercase hexadecimal text.
pub(crate) fn hash(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

pub(crate) fn look(path: &Path) -> Result<Found, PlanError> {
    let about = match fs::symlink_metadata(path) {
        Ok(about) => about,
        // A file may stand where the path has a directory.
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(Found::Nothing);
        }
        Err(error) => return Err(PlanError::io("look at", path)(error)),
    };
    Ok(if about.is_file() {
        Found::File(hash(&fs::read(path).map_err(PlanError::io("read", path))?))
    } else if about.is_dir() {
        Found::Directory
    } else {
        Found::Other
    })
}

/// Makes sure that every directory above `path` that exists is a real one.
pub(crate) fn refuse_links(root: &Path, path: &TreePath) -> Result<(), PlanError> {
    for directory in path.directories() {
        let mut full = root.to_path_buf();
        full.extend(directory.split('/'));
        match fs::symlink_metadata(&full) {
            Ok(about) if about.is_dir() => {}
            Ok(about) if about.is_symlink() => return Err(PlanError::Link { path: full }),
            Ok(_) => return Err(PlanError::InTheWay { path: full }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(PlanError::io("look at", &full)(error)),
        }
    }
    Ok(())
}

pub(crate) fn create_dirs(path: &Path) -> Result<(), PlanError> {
    fs::create_dir_all(path).map_err(PlanError::io("create the directory", path))
}

/// Writes a file that must not exist yet.
pub(crate) fn write_new(path: &Path, bytes: &[u8], executable: bool) -> Result<(), PlanError> {
    let write = || -> io::Result<()> {
        let mut file = fs::File::create_new(path)?;
        file.write_all(bytes)?;
        if executable {
            make_executable(&file)?;
        }
        file.flush()
    };
    write().map_err(PlanError::io("write", path))
}

/// Gives the file that replaces `old` the group and permissions of that one.
#[cfg(unix)]
pub(crate) fn keep_permissions(old: &Path, new: &Path, executable: bool) -> Result<(), PlanError> {
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _, chown};
    let keep = || -> io::Result<()> {
        let about = fs::symlink_metadata(old)?;
        // Nobody can give a file to a group they are not in.
        let _ = chown(new, None, Some(about.gid()));
        let mode = about.permissions().mode() & 0o777;
        let run = if executable { (mode & 0o444) >> 2 } else { 0 };
        fs::set_permissions(new, fs::Permissions::from_mode(mode | run))
    };
    match keep() {
        // The file is the user's own, so only a file system without
        // permissions refuses this.
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => Ok(()),
        result => result.map_err(PlanError::io("set the permissions of", new)),
    }
}

/// Elsewhere a new file takes them from its directory.
#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)] // The other platforms can fail.
pub(crate) fn keep_permissions(_: &Path, _: &Path, _: bool) -> Result<(), PlanError> {
    Ok(())
}

/// Whether two paths lead to one file.
#[cfg(unix)]
pub(crate) fn are_one_file(a: &Path, b: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt as _;
    let (a, b) = (fs::symlink_metadata(a)?, fs::symlink_metadata(b)?);
    Ok((a.dev(), a.ino()) == (b.dev(), b.ino()))
}

/// Whether two paths lead to one file.
#[cfg(windows)]
pub(crate) fn are_one_file(a: &Path, b: &Path) -> io::Result<bool> {
    same_file::is_same_file(a, b)
}

/// Elsewhere the standard library cannot tell. The caller has compared the
/// content.
#[cfg(not(any(unix, windows)))]
#[allow(clippy::unnecessary_wraps)] // The other platforms can fail.
pub(crate) fn are_one_file(_: &Path, _: &Path) -> io::Result<bool> {
    Ok(true)
}

/// Whether two paths belong to the same user.
#[cfg(unix)]
pub(crate) fn have_one_owner(a: &Path, b: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt as _;
    Ok(fs::symlink_metadata(a)?.uid() == fs::symlink_metadata(b)?.uid())
}

/// Elsewhere directories of different users are kept apart by permissions.
#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)] // The other platforms can fail.
pub(crate) fn have_one_owner(_: &Path, _: &Path) -> io::Result<bool> {
    Ok(true)
}

/// Whether two paths belong to the same group.
#[cfg(unix)]
pub(crate) fn have_one_group(a: &Path, b: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt as _;
    Ok(fs::symlink_metadata(a)?.gid() == fs::symlink_metadata(b)?.gid())
}

/// There are no such groups.
#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)] // The other platforms can fail.
pub(crate) fn have_one_group(_: &Path, _: &Path) -> io::Result<bool> {
    Ok(true)
}

/// Lets everyone who may read the file also run it.
#[cfg(unix)]
fn make_executable(file: &fs::File) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    let mode = file.metadata()?.permissions().mode();
    file.set_permissions(fs::Permissions::from_mode(mode | ((mode & 0o444) >> 2)))
}

/// Windows has no such permission.
#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)] // The other platforms can fail.
fn make_executable(_: &fs::File) -> io::Result<()> {
    Ok(())
}

pub(crate) fn rename(from: &Path, to: &Path) -> Result<(), PlanError> {
    fs::rename(from, to).map_err(PlanError::io("move a file to", to))
}

/// Moves a file to a path where nothing may be. A link to it is made first,
/// because only that fails when something appeared there meanwhile.
pub(crate) fn place(from: &Path, to: &Path) -> Result<(), PlanError> {
    match fs::hard_link(from, to) {
        Ok(()) => fs::remove_file(from).map_err(PlanError::io("remove", from)),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            Err(PlanError::ChangedMeanwhile {
                path: to.to_path_buf(),
            })
        }
        Err(error) if error.kind() == io::ErrorKind::StorageFull => {
            Err(PlanError::io("write", to)(error))
        }
        // This file system has no hard links.
        Err(_) if look(to)? == Found::Nothing => rename(from, to),
        Err(_) => Err(PlanError::ChangedMeanwhile {
            path: to.to_path_buf(),
        }),
    }
}

/// Removes a directory with everything in it, when there is one.
pub(crate) fn remove_tree(path: &Path) -> Result<(), PlanError> {
    gone(fs::remove_dir_all(path)).map_err(PlanError::io("remove", path))
}

pub(crate) fn remove_file(path: &Path) -> Result<(), PlanError> {
    gone(fs::remove_file(path)).map_err(PlanError::io("remove", path))
}

fn gone(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
