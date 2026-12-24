//! The licenses of the libraries linked into the command. Most of them ask to
//! travel with a binary.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

/// The package of the command.
const COMMAND: &str = "scaffold-cli";
/// How the names of the files of a license begin.
const NAMES: [&str; 5] = ["license", "licence", "copying", "notice", "unlicense"];

/// What `cargo metadata` says about what the command links for `target`.
pub fn metadata(root: &Path, target: &str) -> Result<Value, String> {
    let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["metadata", "--locked", "--format-version", "1"])
        .args(["--filter-platform", target])
        .current_dir(root)
        .output()
        .map_err(|error| format!("could not run cargo: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    serde_json::from_slice(&output.stdout).map_err(|error| format!("cargo metadata: {error}"))
}

/// The license files of every library linked into the command, from what
/// `cargo metadata` says for one system.
pub fn text(metadata: &Value) -> Result<String, String> {
    let mut all = String::from("The licenses of the libraries linked into this command.\n");
    for library in linked(metadata)? {
        let named = format!("{} {}", of_key(library, "name"), of_key(library, "version"));
        let directory = Path::new(of_key(library, "manifest_path"))
            .parent()
            .ok_or_else(|| format!("{named}: no directory"))?;
        let files = license_files(directory)?;
        if files.is_empty() {
            return Err(format!(
                "{named} has no license file to put into an archive"
            ));
        }
        let license = of_key(library, "license");
        for (file, content) in files {
            let _ = write!(all, "\n==> {named} ({license}): {file}\n\n{content}");
        }
    }
    Ok(all)
}

/// Which packages each package links.
pub fn needs(metadata: &Value) -> BTreeMap<&str, Vec<&str>> {
    list(&metadata["resolve"]["nodes"])
        .iter()
        .map(|node| {
            // Without a kind it is linked; the others are for tests and builds.
            let linked = list(&node["deps"])
                .iter()
                .filter(|dependency| {
                    let kinds = list(&dependency["dep_kinds"]);
                    kinds.iter().any(|kind| kind["kind"].is_null())
                })
                .map(|dependency| of_key(dependency, "pkg"))
                .collect();
            (of_key(node, "id"), linked)
        })
        .collect()
}

/// The id of the package of the command.
pub fn command(metadata: &Value) -> Result<&str, String> {
    list(&metadata["packages"])
        .iter()
        .find(|package| of_key(package, "name") == COMMAND)
        .map(|package| of_key(package, "id"))
        .ok_or_else(|| format!("cargo knows no package `{COMMAND}`"))
}

/// The packages from elsewhere that are linked into the command, by name.
pub fn linked(metadata: &Value) -> Result<Vec<&Value>, String> {
    let packages: BTreeMap<&str, &Value> = list(&metadata["packages"])
        .iter()
        .map(|package| (of_key(package, "id"), package))
        .collect();
    let needs = needs(metadata);
    let mut open = vec![command(metadata)?];
    let mut seen = BTreeSet::new();
    while let Some(id) = open.pop() {
        if seen.insert(id) {
            open.extend(needs.get(id).into_iter().flatten());
        }
    }
    let mut libraries: Vec<&Value> = seen
        .iter()
        .filter_map(|id| packages.get(id).copied())
        // Those of this repository have no source; its license goes beside.
        .filter(|package| !package["source"].is_null())
        .collect();
    libraries.sort_by_key(|package| (of_key(package, "name"), of_key(package, "version")));
    Ok(libraries)
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

pub fn of_key<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// The license files of a library by name, with their text.
fn license_files(directory: &Path) -> Result<BTreeMap<String, String>, String> {
    let failed = |error: std::io::Error| format!("{}: {error}", directory.display());
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(directory).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let lower = name.to_ascii_lowercase();
        if entry.path().is_file() && NAMES.iter().any(|start| lower.starts_with(start)) {
            let bytes = fs::read(entry.path()).map_err(failed)?;
            files.insert(name, String::from_utf8_lossy(&bytes).into_owned());
        }
    }
    Ok(files)
}
