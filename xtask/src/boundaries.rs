//! What the crates may depend on and use. The engine is pure: it gets text
//! and returns text. The command neither starts programs nor uses a network.

use std::fs;
use std::path::Path;

/// Crates that compute a project from templates and answers.
const ENGINE: &[&str] = &[
    "answers",
    "catalog",
    "compose",
    "manifest",
    "merge",
    "questions",
    "render",
    "tree",
];
/// What the engine may use: itself, the checks of agent files, and parsers.
const ENGINE_DEPENDENCIES: &[&str] = &[
    "agent-files",
    "serde",
    "serde_json",
    "sha2",
    "toml",
    "toml_edit",
];
/// What would make output depend on more than templates and answers.
const NOT_IN_ENGINE: &[&str] = &[
    "std::env",
    "std::fs",
    "std::time",
    "std::thread",
    "SystemTime",
    "HashMap",
    "HashSet",
];
/// What no crate of the shipped command uses.
const NOT_IN_COMMAND: &[&str] = &["process::Command", "std::net", "Command::new("];
/// Crates that are never shipped.
const ONLY_FOR_TESTS: &[&str] = &["pty-session"];

pub fn run(root: &Path) -> Result<(), String> {
    let crates = root.join("crates");
    let mut problems = Vec::new();
    let entries = fs::read_dir(&crates).map_err(|error| error.to_string())?;
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let read = |file: &Path| {
            fs::read_to_string(file).map_err(|error| format!("{}: {error}", file.display()))
        };
        problems.extend(check_dependencies(&name, &read(&path.join("Cargo.toml"))?));
        let mut open = vec![path.join("src")];
        while let Some(path) = open.pop() {
            if path.is_dir() {
                let entries = fs::read_dir(&path).map_err(|error| error.to_string())?;
                open.extend(entries.flatten().map(|entry| entry.path()));
            } else if path.extension().is_some_and(|e| e == "rs") {
                let shown = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .display()
                    .to_string();
                problems.extend(check_source(&name, &shown, &read(&path)?));
            }
        }
    }
    problems.sort();
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

fn check_dependencies(name: &str, manifest: &str) -> Vec<String> {
    let manifest: toml::Table = manifest.parse().unwrap_or_default();
    let names = |table: &str| -> Vec<String> {
        let table = manifest.get(table).and_then(toml::Value::as_table);
        table.map_or_else(Vec::new, |t| t.keys().cloned().collect())
    };
    names("dependencies")
        .into_iter()
        .filter_map(|dependency| {
            let short = dependency.strip_prefix("scaffold-").unwrap_or(&dependency);
            if ONLY_FOR_TESTS.contains(&short) {
                return Some(format!("crates/{name}: `{dependency}` is only for tests"));
            }
            let is_allowed = ENGINE.contains(&short) || ENGINE_DEPENDENCIES.contains(&short);
            (ENGINE.contains(&name) && !is_allowed)
                .then(|| format!("crates/{name}: the engine must not depend on `{dependency}`"))
        })
        .collect()
}

fn check_source(name: &str, path: &str, source: &str) -> Vec<String> {
    if ONLY_FOR_TESTS.contains(&name) {
        return Vec::new();
    }
    // Tests at the end of a file may do more.
    let source = source.split("#[cfg(test)]").next().unwrap_or(source);
    let more: &[&str] = if ENGINE.contains(&name) {
        NOT_IN_ENGINE
    } else {
        &[]
    };
    let forbidden = NOT_IN_COMMAND.iter().chain(more);
    forbidden
        .filter(|text| source.contains(**text))
        .map(|text| format!("{path}: uses `{text}`, which this crate must not"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_crate_with_a_clock_or_a_terminal_is_refused() {
        let manifest =
            "[dependencies]\nscaffold-tree.workspace = true\nscaffold-prompt.workspace = true\n";
        assert_eq!(
            check_dependencies("compose", manifest),
            ["crates/compose: the engine must not depend on `scaffold-prompt`"]
        );
        assert_eq!(check_dependencies("cli", manifest), [""; 0]);
        let source = "use std::time::SystemTime;\n";
        assert_eq!(check_source("merge", "x.rs", source).len(), 2);
        assert_eq!(check_source("cli", "x.rs", source).len(), 0);
    }

    #[test]
    fn the_command_starts_no_program() {
        let source = "std::process::Command::new(\"git\");\n";
        assert_ne!(check_source("cli", "x.rs", source).len(), 0);
        assert_eq!(check_source("pty-session", "x.rs", source).len(), 0);
    }
}
