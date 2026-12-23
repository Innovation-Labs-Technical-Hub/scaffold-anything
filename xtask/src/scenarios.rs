//! Every scenario of the specs has a test that names it, and no test names a
//! scenario that does not exist.
//!
//! A test names its scenario in the comment before it:
//! `/// Scenario: <capability>: <title>`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// A capability and the title of one of its scenarios.
type Scenario = (String, String);

pub fn run(root: &Path) -> Result<(), String> {
    let accepted = scenarios(&root.join("openspec/specs"))?;
    let mut known = accepted.clone();
    // A change can bring its tests before it is archived.
    for change in entries(&root.join("openspec/changes"))? {
        let specs = change.join("specs");
        if specs.is_dir() && !change.ends_with("archive") {
            known.extend(scenarios(&specs)?);
        }
    }
    let mut tested = BTreeSet::new();
    let mut open = vec![root.join("crates"), root.join("xtask")];
    while let Some(path) = open.pop() {
        if path.is_dir() {
            open.extend(entries(&path)?);
        } else if path.extension().is_some_and(|e| e == "rs") {
            tested.extend(tests(&read(&path)?));
        }
    }
    let problems = compare(&accepted, &known, &tested);
    if problems.is_empty() {
        println!("{} scenarios, each with a test", accepted.len());
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

fn compare(
    accepted: &BTreeSet<Scenario>,
    known: &BTreeSet<Scenario>,
    tested: &BTreeSet<Scenario>,
) -> Vec<String> {
    let missing = accepted
        .difference(tested)
        .map(|(spec, title)| format!("{spec}: no test names the scenario `{title}`"));
    let unknown = tested
        .difference(known)
        .map(|(spec, title)| format!("a test names `{spec}: {title}`, which is not in the specs"));
    missing.chain(unknown).collect()
}

fn entries(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let failed = |error: std::io::Error| format!("{}: {error}", directory.display());
    fs::read_dir(directory)
        .map_err(failed)?
        .map(|entry| Ok(entry.map_err(failed)?.path()))
        .collect()
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn scenarios(specs: &Path) -> Result<BTreeSet<Scenario>, String> {
    let mut found = BTreeSet::new();
    for capability in entries(specs)? {
        let name = capability.file_name().unwrap_or_default().to_string_lossy();
        found.extend(
            read(&capability.join("spec.md"))?
                .lines()
                .filter_map(|line| line.strip_prefix("#### Scenario: "))
                .map(|title| (name.to_string(), title.trim().to_owned())),
        );
    }
    Ok(found)
}

/// The scenarios named by tests. The name counts only when a test follows.
fn tests(source: &str) -> Vec<Scenario> {
    let lines: Vec<&str> = source.lines().map(str::trim).collect();
    let mut found = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some(named) = line.strip_prefix("/// Scenario: ") else {
            continue;
        };
        let next = lines[index + 1..].iter().find(|line| {
            // An ignored test is run by the task that prepares what it needs.
            let before = ["///", "#[cfg(", "#[ignore = "];
            !before.iter().any(|start| line.starts_with(start))
        });
        if let (Some((spec, title)), Some(&"#[test]")) = (named.split_once(": "), next) {
            found.push((spec.to_owned(), title.trim().to_owned()));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_counts_only_before_a_test() {
        // Put together here, so that this file does not name them itself.
        let mark = "/// Scenario";
        let source = format!(
            "{mark}: a: One\n{mark}: a: Two\n#[cfg(unix)]\n#[test]\nfn x() {{}}\n\
             {mark}: a: Three\nfn helper() {{}}\n"
        );
        let found: Vec<String> = tests(&source).into_iter().map(|(_, title)| title).collect();
        assert_eq!(found, ["One", "Two"]);
    }

    #[test]
    fn scenarios_without_a_test_and_tests_without_a_scenario_are_named() {
        let set = |titles: &[&str]| -> BTreeSet<Scenario> {
            titles
                .iter()
                .map(|t| ("a".to_owned(), (*t).to_owned()))
                .collect()
        };
        let problems = compare(
            &set(&["One", "Two"]),
            &set(&["One", "Two", "Next"]),
            &set(&["Two", "Next", "Old"]),
        );
        assert_eq!(
            problems,
            [
                "a: no test names the scenario `One`",
                "a test names `a: Old`, which is not in the specs"
            ]
        );
    }
}
