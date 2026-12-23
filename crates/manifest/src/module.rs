use std::collections::BTreeMap;

use crate::Manifest;

/// The bytes of one source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    /// Its exact bytes.
    pub bytes: Vec<u8>,
    /// Whether the manifest declares it a program.
    pub executable: bool,
}

impl Content {
    /// The content as text, or `None` for a binary file.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        std::str::from_utf8(&self.bytes).ok()
    }
}

/// A part of a shared file, ready to merge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedFile {
    /// The shared file, relative to the project.
    pub file: String,
    /// The format id.
    pub format: String,
    /// The part.
    pub text: String,
    /// Where the part comes from, relative to the module.
    pub source: String,
}

/// A module with everything it adds to a project.
#[derive(Debug, Clone)]
pub struct Module {
    /// Its manifest.
    pub manifest: Manifest,
    /// Files it owns alone, by path below its placement root.
    pub files: BTreeMap<String, Content>,
    /// Files it owns alone, by path below the project, wherever the module is
    /// placed: its principles, its skills and what is in `project/`.
    pub project_files: BTreeMap<String, Content>,
    /// Its parts of shared files, notices included.
    pub shared: Vec<SharedFile>,
    /// Its part of the root README while no stored lock file fits.
    pub without_lock: Option<SharedFile>,
}

impl Module {
    /// The module id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.manifest.module.id
    }

    /// Whether it is placed once per service.
    #[must_use]
    pub fn is_per_service(&self) -> bool {
        self.manifest.placement.root.contains("{service}")
    }
}
