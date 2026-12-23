//! Finds the stored lock file that was made for a project.

use std::collections::BTreeMap;

use scaffold_catalog::{Catalog, StoredLock, workspace_differences};
use scaffold_manifest::{Library, Problem};
use scaffold_tree::Tree;

/// The dependency manifest of a workspace and of each of its members.
const MANIFEST: &str = "package.json";
/// A directory with this file is a workspace of its own.
const OWN_LOCK: &str = "package-lock.json";

/// What was found for one lock file.
pub(crate) enum Found {
    /// The project has no workspace of this ecosystem.
    NotNeeded,
    /// The text of the stored file that fits.
    Fits(String),
    /// None fits.
    Missing,
}

/// The manifests of the workspace at the root of the project, by directory.
fn manifests(tree: &Tree) -> BTreeMap<String, &str> {
    let paths = |name: &str| -> BTreeMap<String, &[u8]> {
        tree.iter()
            .filter_map(|(path, file)| {
                let directory = path.as_str().strip_suffix(name)?;
                (directory.is_empty() || directory.ends_with('/')).then(|| {
                    let directory = directory.trim_end_matches('/').to_owned();
                    (directory, file.bytes.as_slice())
                })
            })
            .collect()
    };
    let own = paths(OWN_LOCK);
    paths(MANIFEST)
        .into_iter()
        .filter(|(directory, _)| !own.contains_key(directory))
        .filter_map(|(directory, bytes)| Some((directory, std::str::from_utf8(bytes).ok()?)))
        .collect()
}

/// Looks for the stored file called `file` that fits the project. `render`
/// gives a stored text the names of the project.
pub(crate) fn find<E>(
    catalog: &Catalog,
    file: &str,
    tree: &Tree,
    render: impl Fn(&str) -> Result<String, E>,
) -> Result<Found, E> {
    let manifests = manifests(tree);
    if !manifests.contains_key("") {
        return Ok(Found::NotNeeded);
    }
    for lock in catalog.locks.iter().filter(|lock| lock.file == file) {
        let text = render(&lock.text)?;
        if workspace_differences(&text, &manifests).is_ok_and(|found| found.is_empty()) {
            return Ok(Found::Fits(text));
        }
    }
    Ok(Found::Missing)
}

/// The lock files a project should have and has not. `has` says whether the
/// project has a file.
pub(crate) fn missing(library: &Library, has: impl Fn(&str) -> bool) -> Vec<String> {
    library
        .iter()
        .filter_map(|module| Some(&module.manifest.lock.as_ref()?.file))
        .filter(|file| has(MANIFEST) && !has(file))
        .cloned()
        .collect()
}

/// Says why a tested combination, written with the sample identity, has no
/// lock file.
pub(crate) fn why_missing(catalog: &Catalog, combination: &str, sample: &Tree) -> Problem {
    let own = catalog.locks.iter().find(|l| l.combination == combination);
    let place = |lock: &StoredLock| format!("catalog/locks/{}/{}", lock.combination, lock.file);
    match own.map(|lock| (lock, workspace_differences(&lock.text, &manifests(sample)))) {
        None => Problem::new(
            "catalog/locks",
            format!("the combination `{combination}` has no lock file that fits it"),
        ),
        Some((lock, Err(reason))) => Problem::new(place(lock), reason),
        Some((lock, Ok(differences))) => Problem::new(
            place(lock),
            format!("does not fit its combination: {}", differences.join(", ")),
        ),
    }
}
