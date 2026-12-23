use std::collections::BTreeMap;

use crate::MergeError;

/// Which module set each key first.
#[derive(Debug, Default)]
pub(crate) struct Owners(BTreeMap<String, String>);

impl Owners {
    /// Notes that `module` set `key`, unless another module did before.
    pub(crate) fn record(&mut self, key: &str, module: &str) {
        self.0
            .entry(key.to_owned())
            .or_insert_with(|| module.to_owned());
    }

    /// The error for `module` disagreeing about `key`.
    pub(crate) fn conflict(&self, key: &str, module: &str) -> MergeError {
        MergeError::Conflict {
            key: key.to_owned(),
            first: self.0.get(key).cloned().unwrap_or_default(),
            second: module.to_owned(),
        }
    }
}

/// The key of `name` below `parent`.
pub(crate) fn child(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    }
}
