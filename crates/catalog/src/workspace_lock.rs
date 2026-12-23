//! Lock files of workspaces that several modules add members to.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

/// The groups of a manifest that decide what is installed.
const GROUPS: [&str; 4] = [
    "dependencies",
    "devDependencies",
    "optionalDependencies",
    "peerDependencies",
];
/// Settings of the root manifest that the lock file repeats.
const SETTINGS: [&str; 2] = ["overrides", "trustedDependencies"];

/// A lock file made for a tested combination, written with the sample
/// identity like every module file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredLock {
    /// The combination it was made for.
    pub combination: String,
    /// Its name at the root of a project, such as `bun.lock`.
    pub file: String,
    /// Its content.
    pub text: String,
}

/// Whether the check can compare a lock file of this name with its manifests.
pub(crate) fn is_known(file: &str) -> bool {
    file == "bun.lock"
}

/// Says where a lock file and the manifests of a workspace disagree; nothing
/// when it was made for exactly these. `manifests` holds every `package.json`
/// by its directory, with an empty name for the root.
///
/// # Errors
///
/// Fails when one of the files cannot be read.
pub fn workspace_differences(
    lock: &str,
    manifests: &BTreeMap<String, &str>,
) -> Result<Vec<String>, String> {
    let lock: Value =
        serde_json::from_str(&without_trailing_commas(lock)).map_err(|e| e.to_string())?;
    let locked = lock
        .get("workspaces")
        .and_then(Value::as_object)
        .ok_or("the lock file has no `workspaces`")?;
    let mut found = Vec::new();
    let places: BTreeSet<&String> = locked.keys().chain(manifests.keys()).collect();
    for place in places {
        let shown = if place.is_empty() { "the root" } else { place };
        match (locked.get(place), manifests.get(place)) {
            (Some(locked), Some(manifest)) => {
                let manifest: Value =
                    serde_json::from_str(manifest).map_err(|e| format!("{shown}: {e}"))?;
                if locked.get("name") != manifest.get("name") {
                    found.push(format!("{shown} has another name"));
                }
                for group in GROUPS {
                    found.extend(
                        changed(locked.get(group), manifest.get(group))
                            .map(|name| format!("{shown} asks for another `{name}`")),
                    );
                }
                if place.is_empty() {
                    for name in SETTINGS {
                        if !same(lock.get(name), manifest.get(name)) {
                            found.push(format!("the root has other `{name}`"));
                        }
                    }
                }
            }
            (None, _) => found.push(format!("{shown} is not in the lock file")),
            (_, None) => found.push(format!("{shown} is only in the lock file")),
        }
    }
    Ok(found)
}

/// The names whose versions differ between two groups of dependencies.
fn changed<'a>(a: Option<&'a Value>, b: Option<&'a Value>) -> impl Iterator<Item = &'a String> {
    let entries = |group: Option<&'a Value>| -> BTreeSet<(&'a String, String)> {
        let entries = group.and_then(Value::as_object).into_iter().flatten();
        entries.map(|(name, v)| (name, v.to_string())).collect()
    };
    let differing: BTreeSet<&String> = entries(a)
        .symmetric_difference(&entries(b))
        .map(|(name, _)| *name)
        .collect();
    differing.into_iter()
}

/// Whether two settings are the same; the order of a list has no meaning.
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    let sorted = |value: Option<&Value>| match value {
        Some(Value::Array(list)) => {
            let mut list: Vec<String> = list.iter().map(Value::to_string).collect();
            list.sort();
            list.join(",")
        }
        Some(value) => value.to_string(),
        None => String::new(),
    };
    sorted(a) == sorted(b)
}

/// Bun writes JSON with a comma after the last entry.
fn without_trailing_commas(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    let mut comma = None;
    let (mut in_string, mut escaped) = (false, false);
    for c in text.chars() {
        if in_string {
            in_string = escaped || c != '"';
            escaped = !escaped && c == '\\';
        } else if c == ',' {
            comma = Some(clean.len());
        } else if matches!(c, '}' | ']') {
            if let Some(at) = comma.take() {
                clean.remove(at);
            }
        } else if !c.is_whitespace() {
            comma = None;
            in_string = c == '"';
        }
        clean.push(c);
    }
    clean
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_comma_before_a_closing_bracket_is_dropped() {
        assert_eq!(
            without_trailing_commas("{\"a,}\": [1, 2,\n], \"b\\\",]\": {},\n}"),
            "{\"a,}\": [1, 2\n], \"b\\\",]\": {}\n}"
        );
    }

    #[test]
    fn a_lock_file_fits_only_the_manifests_it_was_made_for() {
        let lock = r#"{"workspaces": {
            "": {"name": "x", "devDependencies": {"t": "1.0.0",},},
            "apps/web": {"name": "@x/web", "dependencies": {"a": "2.0.0",},},
        }, "trustedDependencies": ["b", "a"],}"#;
        let root =
            r#"{"name":"x","devDependencies":{"t":"1.0.0"},"trustedDependencies":["a","b"]}"#;
        let differences = |root: &str, web: Option<&str>| {
            let mut manifests = BTreeMap::from([(String::new(), root)]);
            manifests.extend(web.map(|web| ("apps/web".to_owned(), web)));
            workspace_differences(lock, &manifests).expect("readable")
        };
        let web = r#"{"name":"@x/web","dependencies":{"a":"2.0.0"}}"#;
        assert_eq!(differences(root, Some(web)), [""; 0]);
        assert_eq!(
            differences(root, None),
            ["apps/web is only in the lock file"]
        );
        assert_eq!(
            differences(root, Some(&web.replace("2.0.0", "2.0.1"))),
            ["apps/web asks for another `a`"]
        );
        assert_eq!(
            differences(&root.replace(r#"["a","b"]"#, r#"["a"]"#), Some(web)),
            ["the root has other `trustedDependencies`"]
        );
    }
}
