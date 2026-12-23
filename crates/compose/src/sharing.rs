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

    /// Merges every file. Gives its path, its first contributor and its text.
    pub(crate) fn merge(self) -> Result<Vec<(String, String, String)>, ComposeError> {
        self.0
            .into_iter()
            .map(|(file, parts)| {
                let text = merge_file(&file, &parts)?;
                let owner = parts.into_iter().next().map(|part| part.module);
                Ok((file, owner.unwrap_or_default(), text))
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
