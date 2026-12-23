//! The texts of the command line, by id. English is the source language.

use std::sync::LazyLock;

use scaffold_catalog::Messages;

const ENGLISH: &str = include_str!("messages/en.toml");

// A test makes sure that the file can be read and has every id.
static MESSAGES: LazyLock<Messages> =
    LazyLock::new(|| Messages::parse(ENGLISH).unwrap_or_default());

/// The text with this id.
pub(crate) fn text(id: &str) -> String {
    fill(id, &[])
}

/// The text with this id, with values for its `{names}`.
pub(crate) fn fill(id: &str, values: &[(&str, &str)]) -> String {
    MESSAGES.fill(id, values)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use super::*;

    /// The ids in calls of `text` and `fill`, in every source file.
    fn used() -> BTreeSet<String> {
        let mut used = BTreeSet::new();
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for entry in fs::read_dir(source).expect("the sources") {
            let path = entry.expect("an entry").path();
            if path.ends_with("texts.rs") {
                continue; // This file.
            }
            let Ok(source) = fs::read_to_string(&path) else {
                continue; // The directory of the messages.
            };
            for call in ["text(", "fill("] {
                for (start, _) in source.match_indices(call) {
                    let rest = source[start + call.len()..].trim_start();
                    if let Some((id, _)) =
                        rest.strip_prefix('"').and_then(|rest| rest.split_once('"'))
                    {
                        used.insert(id.to_owned());
                    }
                }
            }
        }
        used
    }

    #[test]
    fn every_text_exists_and_is_used() {
        let messages = Messages::parse(ENGLISH).expect("the texts are valid");
        let known: BTreeSet<String> = messages.ids().map(str::to_owned).collect();
        assert_eq!(used(), known);
    }
}
