//! Files that several modules contribute to.

use std::collections::BTreeMap;

use scaffold_merge::{Format, Fragment};

use crate::ComposeError;

/// One module's part of a shared file, with the user's identity applied.
pub(crate) struct Part {
    pub(crate) module: String,
    pub(crate) format: String,
    pub(crate) text: String,
}

/// The parts of every shared file, in module order.
#[derive(Default)]
pub(crate) struct Shared(BTreeMap<String, Vec<Part>>);

impl Shared {
    pub(crate) fn add(&mut self, file: String, part: Part) {
        self.0.entry(file).or_default().push(part);
    }

    /// Adds a part right behind the one the same module already has.
    pub(crate) fn add_behind(&mut self, file: String, part: Part) {
        let parts = self.0.entry(file).or_default();
        let own = parts.iter().rposition(|p| p.module == part.module);
        parts.insert(own.map_or(parts.len(), |index| index + 1), part);
    }

    /// Merges one file.
    pub(crate) fn merge_one(&self, file: &str) -> Result<String, ComposeError> {
        self.0
            .get(file)
            .map_or_else(|| Ok(String::new()), |parts| merge_file(file, parts))
    }

    /// Merges every file. Gives its path, its first contributor and its text.
    pub(crate) fn merge(&self) -> Result<Vec<(String, String, String)>, ComposeError> {
        self.0
            .iter()
            .map(|(file, parts)| {
                let text = merge_file(file, parts)?;
                let owner = parts.first().map(|part| part.module.clone());
                Ok((file.clone(), owner.unwrap_or_default(), text))
            })
            .collect()
    }
}

fn merge_file(file: &str, parts: &[Part]) -> Result<String, ComposeError> {
    let modules = || parts.iter().map(|part| part.module.clone()).collect();
    let Some(first) = parts.first() else {
        return Ok(String::new());
    };
    if parts.iter().any(|part| part.format != first.format) {
        return Err(ComposeError::Formats {
            file: file.to_owned(),
            modules: modules(),
        });
    }
    let Some(format) = Format::from_id(&first.format) else {
        return if parts.len() == 1 {
            Ok(first.text.clone())
        } else {
            Err(ComposeError::NoMerger {
                file: file.to_owned(),
                format: first.format.clone(),
                modules: modules(),
            })
        };
    };
    let fragments: Vec<Fragment<'_>> = parts
        .iter()
        .map(|part| Fragment {
            module: &part.module,
            text: &part.text,
        })
        .collect();
    scaffold_merge::merge(format, &fragments).map_err(|error| ComposeError::Merge {
        file: file.to_owned(),
        error,
    })
}
