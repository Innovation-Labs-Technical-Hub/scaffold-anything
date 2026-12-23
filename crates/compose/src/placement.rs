use std::collections::{BTreeMap, BTreeSet};

use scaffold_manifest::{Kind, Library, Module};
use scaffold_questions::Answered;

use crate::ComposeError;

/// The kinds whose absence a module of kind `base` can wait for.
const KINDS: &[Kind] = &[Kind::Platform, Kind::Stack, Kind::Infrastructure];

/// A module at one place of the project.
#[derive(Debug, Clone, Copy)]
pub struct Placed<'a> {
    /// The module.
    pub module: &'a Module,
    /// The service it is placed for.
    pub service: Option<&'a str>,
}

/// Every module the answers select, with everything those require, ordered by
/// kind, then id, then service.
pub(crate) fn select<'a>(
    library: &'a Library,
    answered: &'a [Answered<'_>],
) -> Result<Vec<Placed<'a>>, ComposeError> {
    let base = |without: Option<Kind>| {
        library
            .iter()
            .map(|module| (&module.manifest.module, module.id()))
            .filter(move |(module, _)| module.kind == Kind::Base && module.only_without == without)
            .map(|(_, id)| (id, None))
    };
    let mut open: Vec<(&str, Option<&str>)> = base(None).collect();
    for answered in answered {
        for option in &answered.options {
            let service = answered.service.as_deref();
            open.extend(option.modules.iter().map(|id| (id.as_str(), service)));
        }
    }
    let mut placed = BTreeMap::new();
    place(library, open, &mut placed)?;
    let kinds: BTreeSet<Kind> = placed.keys().map(|(kind, _, _)| *kind).collect();
    let missing = KINDS.iter().filter(|kind| !kinds.contains(kind));
    let starters = missing.flat_map(|kind| base(Some(*kind))).collect();
    place(library, starters, &mut placed)?;
    let placed: Vec<Placed<'_>> = placed.into_values().collect();
    refuse_conflicts(&placed)?;
    Ok(placed)
}

/// Every module by kind, id and service, which is the order of composition.
type Places<'a> = BTreeMap<(Kind, &'a str, Option<&'a str>), Placed<'a>>;

/// Places the modules in `open` and everything they require.
fn place<'a>(
    library: &'a Library,
    mut open: Vec<(&'a str, Option<&'a str>)>,
    placed: &mut Places<'a>,
) -> Result<(), ComposeError> {
    while let Some((id, service)) = open.pop() {
        // Validation made sure that every named module exists.
        let Some(module) = library.get(id) else {
            continue;
        };
        let place = service.filter(|_| module.is_per_service());
        if module.is_per_service() && place.is_none() {
            return Err(ComposeError::NoService {
                module: id.to_owned(),
            });
        }
        let key = (module.manifest.module.kind, module.id(), place);
        let new = Placed {
            module,
            service: place,
        };
        if placed.insert(key, new).is_none() {
            let required = &module.manifest.requires.modules;
            open.extend(required.iter().map(|id| (id.as_str(), service)));
        }
    }
    Ok(())
}

fn refuse_conflicts(placed: &[Placed<'_>]) -> Result<(), ComposeError> {
    for one in placed {
        for id in &one.module.manifest.conflicts.modules {
            if placed.iter().any(|other| other.module.id() == id) {
                return Err(ComposeError::Conflict {
                    first: one.module.id().to_owned(),
                    second: id.clone(),
                });
            }
        }
    }
    Ok(())
}
