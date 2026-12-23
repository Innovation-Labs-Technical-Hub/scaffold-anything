//! Which options can affect each other, computed from their modules.

use std::collections::BTreeSet;

use scaffold_catalog::CatalogOption;
use scaffold_manifest::{Library, Module};
use scaffold_merge::Format;

/// Every module contributes its tools here; a clash in it is found by
/// composing, without building anything.
const TOOLCHAIN_FILE: &str = "mise.toml";

/// The modules an option brings in, with everything they require.
pub(crate) fn modules<'a>(library: &'a Library, option: &CatalogOption) -> Vec<&'a Module> {
    let mut found: Vec<&Module> = Vec::new();
    let mut open: Vec<&str> = option.modules.iter().map(String::as_str).collect();
    while let Some(id) = open.pop() {
        if found.iter().any(|module| module.id() == id) {
            continue;
        }
        if let Some(module) = library.get(id) {
            open.extend(module.manifest.requires.modules.iter().map(String::as_str));
            found.push(module);
        }
    }
    found
}

/// Whether two options can never be in one project.
pub(crate) fn conflict(library: &Library, a: &CatalogOption, b: &CatalogOption) -> bool {
    let (a, b) = (modules(library, a), modules(library, b));
    let refuses = |one: &Module, other: &Module| {
        one.manifest
            .conflicts
            .modules
            .iter()
            .any(|id| id == other.id())
    };
    a.iter()
        .any(|a| b.iter().any(|b| refuses(a, b) || refuses(b, a)))
}

/// Whether one option can break the other, so that both need a combination
/// that holds them together.
pub(crate) fn interact(library: &Library, a: &CatalogOption, b: &CatalogOption) -> bool {
    let (a, b) = (modules(library, a), modules(library, b));
    // What both bring in is the same for both and tested with either.
    let shared: BTreeSet<&str> = a
        .iter()
        .map(|module| module.id())
        .filter(|id| b.iter().any(|module| module.id() == *id))
        .collect();
    let own = |module: &&&Module| !shared.contains(module.id());
    a.iter()
        .filter(own)
        .any(|a| b.iter().filter(own).any(|b| affects(a, b) || affects(b, a)))
}

fn affects(one: &Module, other: &Module) -> bool {
    let (a, b) = (&one.manifest, &other.manifest);
    let ecosystem = a.module.ecosystem.is_some() && a.module.ecosystem == b.module.ecosystem;
    let contract = a
        .interaction
        .provides
        .iter()
        .any(|contract| b.interaction.consumes.contains(contract));
    let declared = a
        .interaction
        .interacts_with
        .iter()
        .any(|id| id == other.id());
    ecosystem || contract || declared || share_values(one, other)
}

fn share_values(one: &Module, other: &Module) -> bool {
    one.shared
        .iter()
        .filter(|part| part.file != TOOLCHAIN_FILE)
        .filter(|part| Format::from_id(&part.format).is_none_or(Format::holds_values))
        .any(|part| other.shared.iter().any(|theirs| theirs.file == part.file))
}
