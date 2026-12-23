//! Every version a module uses is the one the catalog pins.

use scaffold_manifest::{Content, Library, Module, Problem};

use crate::versions::is_exact;
use crate::{Versions, lock_files, readers};

/// Compares the versions in every module's files with the catalog.
#[must_use]
pub fn check_versions(versions: &Versions, library: &Library) -> Vec<Problem> {
    let mut problems: Vec<Problem> = versions
        .pins
        .iter()
        .filter_map(|pin| Some((pin, pin.only_for.as_ref()?)))
        .filter(|(_, module)| library.get(module).is_none())
        .map(|(pin, module)| {
            let message = format!("`{}` is for `{module}`, which does not exist", pin.id);
            Problem::new("catalog/versions.toml", message)
        })
        .collect();
    let locked = |module: &Module| {
        let ecosystem = &module.manifest.module.ecosystem;
        ecosystem.is_some()
            && library
                .iter()
                .any(|m| m.manifest.lock.is_some() && m.manifest.module.ecosystem == *ecosystem)
    };
    for module in library.iter() {
        for (path, text) in texts(module) {
            let place = format!("modules/{}/{path}", module.id().replace('.', "/"));
            let name = path.rsplit('/').next().unwrap_or(&path);
            match readers::read(name, text) {
                Err(reason) => problems.push(Problem::new(&place, reason)),
                Ok(declared) => problems.extend(declared.iter().filter_map(|found| {
                    let message = compare(versions, module.id(), &found.id, &found.version)?;
                    Some(Problem::new(&place, message))
                })),
            }
        }
        problems.extend(check_lock_files(module, locked(module)));
        problems.extend(check_sums(module));
    }
    problems
}

fn compare(versions: &Versions, module: &str, id: &str, version: &str) -> Option<String> {
    if !is_exact(id, version) {
        return Some(format!(
            "`{module}` uses `{id}` at `{version}`, which is not an exact version"
        ));
    }
    match versions.get(id, module) {
        None => Some(format!(
            "`{module}` uses `{id}` {version}, which the catalog does not pin"
        )),
        Some(pin) if pin.version != version => Some(format!(
            "`{module}` uses `{id}` {version}, but the catalog pins {}",
            pin.version
        )),
        Some(_) => None,
    }
}

/// `is_member` says that the module adds to a workspace whose lock files the
/// catalog stores.
fn check_lock_files(module: &Module, is_member: bool) -> Vec<Problem> {
    let mut problems = Vec::new();
    for (path, content) in &module.files {
        let Some(directory) = path.strip_suffix("package.json") else {
            continue;
        };
        if !(directory.is_empty() || directory.ends_with('/')) {
            continue;
        }
        let lock = module.files.get(&format!("{directory}package-lock.json"));
        let place = format!(
            "modules/{}/files/{directory}package-lock.json",
            module.id().replace('.', "/")
        );
        let Some(lock) = lock else {
            if is_member {
                continue;
            }
            problems.push(Problem::new(
                place,
                format!("`{}` has a package.json without its lock file", module.id()),
            ));
            continue;
        };
        let (Some(manifest), Some(lock)) = (content.text(), lock.text()) else {
            continue;
        };
        match lock_files::out_of_step(manifest, lock) {
            Err(reason) => problems.push(Problem::new(place, reason)),
            Ok(names) => problems.extend(names.iter().map(|name| {
                Problem::new(
                    &place,
                    format!(
                        "`{}` has `{name}` at another version than its package.json; run `npm install --package-lock-only`",
                        module.id()
                    ),
                )
            })),
        }
    }
    problems
}

/// The sums of a Go module are what a lock file is elsewhere.
fn check_sums(module: &Module) -> Vec<Problem> {
    let mut problems = Vec::new();
    for (path, content) in &module.files {
        let Some(directory) = path.strip_suffix("go.mod") else {
            continue;
        };
        let sums = module.files.get(&format!("{directory}go.sum"));
        let sums = sums.and_then(Content::text).unwrap_or_default();
        // What cannot be read is reported with the versions.
        let manifest = content.text().unwrap_or_default();
        for name in lock_files::without_a_sum(manifest, sums).unwrap_or_default() {
            problems.push(Problem::new(
                format!(
                    "modules/{}/files/{directory}go.sum",
                    module.id().replace('.', "/")
                ),
                format!(
                    "`{}` has no sum for `{name}`; run `go mod tidy`",
                    module.id()
                ),
            ));
        }
    }
    problems
}

/// Every text file of the module, shared parts under the name of the file
/// they go into.
fn texts(module: &Module) -> Vec<(String, &str)> {
    let own = module
        .files
        .iter()
        .map(|(path, content)| (format!("files/{path}"), content));
    let own = own
        .chain(
            module
                .project_files
                .iter()
                .map(|(path, content)| (format!("project/{path}"), content)),
        )
        .filter_map(|(path, content)| Some((path, content.text()?)));
    let shared = module.shared.iter().map(|part| {
        let name = part.file.rsplit('/').next().unwrap_or(&part.file);
        (format!("contrib/{name}"), part.text.as_str())
    });
    own.chain(shared).collect()
}
