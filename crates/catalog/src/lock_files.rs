//! Compares a dependency manifest with the lock file next to it.

use serde_json::Value;

use crate::readers::go_requirements;

/// Returns the dependencies `lock` does not hold at the version `manifest`
/// asks for. Both are the texts of `package.json` and `package-lock.json`.
pub(crate) fn out_of_step(manifest: &str, lock: &str) -> Result<Vec<String>, String> {
    let manifest: Value = serde_json::from_str(manifest).map_err(|e| e.to_string())?;
    let lock: Value = serde_json::from_str(lock).map_err(|e| e.to_string())?;
    let packages = lock
        .get("packages")
        .and_then(Value::as_object)
        .ok_or("the lock file has no `packages`")?;
    let mut found = Vec::new();
    for group in ["dependencies", "devDependencies", "optionalDependencies"] {
        let wanted = manifest.get(group).and_then(Value::as_object);
        for (name, version) in wanted.into_iter().flatten() {
            let asked = packages.get("").and_then(|root| root.get(group)?.get(name));
            let installed = packages
                .get(&format!("node_modules/{name}"))
                .and_then(|package| package.get("version"));
            if asked != Some(version) || installed != Some(version) {
                found.push(name.clone());
            }
        }
    }
    Ok(found)
}

/// Returns the modules that `sums`, the text of a `go.sum`, does not hold at
/// the version `manifest`, the text of its `go.mod`, asks for.
pub(crate) fn without_a_sum(manifest: &str, sums: &str) -> Result<Vec<String>, String> {
    let held: Vec<(&str, &str)> = sums
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((words.next()?, words.next()?))
        })
        .collect();
    Ok(go_requirements(manifest)?
        .into_iter()
        .filter(|(name, version, _)| *name != "go" && !held.contains(&(name, version)))
        .map(|(name, _, _)| name.to_owned())
        .collect())
}
