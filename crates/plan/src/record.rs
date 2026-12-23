use std::collections::BTreeMap;

use scaffold_tree::TreePath;
use serde::{Deserialize, Serialize};

/// Where the record is stored in a project.
pub(crate) const RECORD_FILE: &str = ".scaffold/files.toml";

const SCHEMA: u32 = 1;

const HEADER: &str = "\
# The files scaffold wrote, with the hash of what it wrote. This tells your
# changes from its own output. Written by scaffold; do not edit.

";

/// What the tool recorded about one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorded {
    /// The SHA-256 of the bytes the tool wrote.
    pub sha256: String,
    /// The module that owns the file.
    pub module: String,
}

/// Every file the tool wrote, by path.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record(pub(crate) BTreeMap<TreePath, Recorded>);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    schema: u32,
    #[serde(default)]
    file: Vec<StoredFile>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredFile {
    path: String,
    sha256: String,
    module: String,
}

impl Record {
    /// Every recorded file, ordered by path.
    pub fn iter(&self) -> impl Iterator<Item = (&TreePath, &Recorded)> {
        self.0.iter()
    }

    /// Reads the stored form. The text comes from a project, so nothing in it
    /// is trusted: a path that leads out of the project is refused.
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let stored: Stored = toml::from_str(text).map_err(|e| e.message().to_owned())?;
        if stored.schema != SCHEMA {
            return Err(format!(
                "it has format {}, and this version reads format {SCHEMA}",
                stored.schema
            ));
        }
        let mut files = BTreeMap::new();
        for file in stored.file {
            let path = TreePath::new(&file.path).map_err(|error| error.to_string())?;
            if !is_hash(&file.sha256) {
                return Err(format!("`{path}` has no valid hash"));
            }
            let recorded = Recorded {
                sha256: file.sha256,
                module: file.module,
            };
            if files.insert(path, recorded).is_some() {
                return Err(format!("`{}` is listed twice", file.path));
            }
        }
        Ok(Self(files))
    }

    pub(crate) fn to_text(&self) -> String {
        let stored = Stored {
            schema: SCHEMA,
            file: self
                .0
                .iter()
                .map(|(path, recorded)| StoredFile {
                    path: path.as_str().to_owned(),
                    sha256: recorded.sha256.clone(),
                    module: recorded.module.clone(),
                })
                .collect(),
        };
        // Texts and a number always have a TOML form.
        let body = toml::to_string(&stored).unwrap_or_default();
        format!("{HEADER}{body}")
    }
}

pub(crate) fn is_hash(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(path: &str) -> String {
        format!(
            "schema = 1\n\n[[file]]\npath = {path:?}\nsha256 = \"{}\"\nmodule = \"base\"\n",
            "a".repeat(64)
        )
    }

    #[test]
    fn what_is_written_is_read_back() {
        let record = Record::parse(&stored("docs/a.md")).expect("valid");
        assert_eq!(Record::parse(&record.to_text()).expect("valid"), record);
    }

    #[test]
    fn paths_out_of_the_project_and_damaged_entries_are_refused() {
        for text in [
            stored("../outside"),
            stored("/etc/passwd"),
            stored(".git/config"),
            stored("a").replace("aaaa", "zzzz"),
            stored("a").replace("schema = 1", "schema = 2"),
            format!("{0}{1}", stored("a"), stored("a").replace("schema = 1", "")),
            "schema = 1\n[[file]]\n".to_owned(),
            "<<<<<<< ours".to_owned(),
        ] {
            assert!(Record::parse(&text).is_err(), "{text}");
        }
    }
}
