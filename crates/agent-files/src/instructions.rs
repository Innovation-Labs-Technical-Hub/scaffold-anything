//! Checks of the instruction files `AGENTS.md` and `CLAUDE.md`.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::{AGENTS_MD, AGENTS_MD_MAX_BYTES, CLAUDE_MD, CLAUDE_MD_CONTENT, Error, Finding};

/// State of `CLAUDE.md` relative to what it must hold.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ClaudeMd {
    Correct,
    Missing,
    Other,
}

pub(crate) fn check_agents_md(root: &Path) -> Result<Option<Finding>, Error> {
    let path = root.join(AGENTS_MD);
    match fs::metadata(&path) {
        Ok(meta) if meta.is_file() && meta.len() > AGENTS_MD_MAX_BYTES => {
            Ok(Some(Finding::AgentsMdTooLarge { bytes: meta.len() }))
        }
        Ok(meta) if meta.is_file() => Ok(None),
        Ok(_) => Ok(Some(Finding::AgentsMdMissing)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Some(Finding::AgentsMdMissing)),
        Err(e) => Err(Error::io(path, e)),
    }
}

pub(crate) fn read_claude_md(root: &Path) -> Result<ClaudeMd, Error> {
    let path = root.join(CLAUDE_MD);
    match fs::read(&path) {
        Ok(bytes) if bytes == CLAUDE_MD_CONTENT.as_bytes() => Ok(ClaudeMd::Correct),
        Ok(_) => Ok(ClaudeMd::Other),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(ClaudeMd::Missing),
        Err(e) => Err(Error::io(path, e)),
    }
}

pub(crate) fn claude_md_finding(state: &ClaudeMd) -> Option<Finding> {
    match state {
        ClaudeMd::Correct => None,
        ClaudeMd::Missing => Some(Finding::ClaudeMdMissing),
        ClaudeMd::Other => Some(Finding::ClaudeMdNotAnImport),
    }
}
