//! Names in a target, as they were typed.
//!
//! Windows reads some paths as other paths: `ends.` becomes `ends`, `con`
//! becomes a device and `a:b` leads to drive `A`. Once that has happened the
//! name the user gave is gone, so it is checked before. Other platforms take
//! every name as it is; the names to create are checked there like all others.

use std::path::{Component, Path, PathBuf, Prefix};

use scaffold_tree::{NameProblem, check_name};

use crate::PlanError;

/// Refuses a name that Windows would not take as it is written.
///
/// A directory that exists is taken whatever it is called, unless its name ends
/// with a dot or a space: Windows would open another one.
pub(crate) fn refuse_rewritten_names(path: &Path) -> Result<(), PlanError> {
    if !cfg!(windows) {
        return Ok(());
    }
    let mut walked = PathBuf::new();
    let mut parts = path.components().peekable();
    while let Some(part) = parts.next() {
        walked.push(part);
        match part {
            // Windows takes such a path letter for letter.
            Component::Prefix(prefix) if prefix.kind().is_verbatim() => return Ok(()),
            // A drive without `\` after it: `a:b` is a name to the user, who
            // cannot have meant the directory `b` of drive `A`.
            Component::Prefix(prefix) if matches!(prefix.kind(), Prefix::Disk(_)) => {
                if let Some(Component::Normal(name)) = parts.peek() {
                    let mut written = prefix.as_os_str().to_os_string();
                    written.push(name);
                    return Err(refused(&written, NameProblem::Character(':')));
                }
            }
            Component::Normal(name) => {
                let Err(problem) = check_name(&name.to_string_lossy()) else {
                    continue;
                };
                let is_another = problem == NameProblem::TrailingSpaceOrDot;
                if is_another || !walked.is_dir() {
                    return Err(refused(name, problem));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn refused(name: &std::ffi::OsStr, problem: NameProblem) -> PlanError {
    PlanError::Name {
        name: name.to_string_lossy().escape_debug().to_string(),
        problem,
    }
}
