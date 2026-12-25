//! What the command of a system writes: a project of every tested combination
//! it offers, written down to be compared between the systems.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use scaffold_compose::Engine;
use toml::{Table, Value};

use crate::release::collect;

/// Fixed, so that every system writes the same projects.
const PROJECT: &str = "\
schema = 1

[project]
name = \"Order Desk\"
slug = \"order-desk\"
copyright_holder = \"Acme\"
year = 2026
";

const ANSWERS: &str = ".scaffold/answers.toml";
const RECORD: &str = ".scaffold/files.toml";

/// Creates a project in `directory` from the answers in `file`.
pub type Create<'a> = dyn Fn(&Path, &Path) -> Result<(), String> + 'a;

/// Creates a project for each offered combination below `work`, and writes what
/// they hold to `to`. Each line starts with the combination it is about.
pub fn record(work: &Path, to: &Path, create: &Create) -> Result<(), String> {
    let mut recorded = String::new();
    for (id, answers) in offered()? {
        let file = work.join(format!("answers-{id}.toml"));
        fs::write(&file, answers).map_err(|error| failed(&file, &error))?;
        let project = work.join("projects").join(&id);
        create(&file, &project).map_err(|error| format!("{id}: {error}"))?;
        for line in written(&project).map_err(|error| format!("{id}: {error}"))? {
            let _ = writeln!(recorded, "{id}: {line}");
        }
    }
    fs::write(to, recorded).map_err(|error| failed(to, &error))
}

/// The tested combinations the command offers, each as an answers file. It
/// refuses to create one with an option that is held back.
fn offered() -> Result<Vec<(String, String)>, String> {
    let engine = Engine::load(&scaffold_sources::embedded(), env!("CARGO_PKG_VERSION"));
    let engine = engine.map_err(|problems| {
        let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
        problems.join("\n")
    })?;
    // To see which options a combination holds, also those not offered.
    let engine = engine.with_held_back();
    let mut offered = Vec::new();
    for (id, choices) in engine.combinations()? {
        let answered = engine.questions().resolve(&choices);
        let answered = answered.map_err(|error| format!("{id}: {error}"))?;
        let is_held_back = answered
            .iter()
            .flat_map(|answer| &answer.options)
            .any(|option| option.held_back.is_some());
        if is_held_back {
            continue;
        }
        let mut answers: Table = PROJECT.parse().map_err(|error| format!("{error}"))?;
        let combinations = &engine.catalog().combinations;
        if let Some(combination) = combinations.iter().find(|one| one.id == id) {
            merge(&mut answers, &combination.answers);
        }
        offered.push((id, answers.to_string()));
    }
    Ok(offered)
}

fn merge(into: &mut Table, from: &Table) {
    for (key, value) in from {
        match (into.get_mut(key), value) {
            (Some(Value::Table(into)), Value::Table(from)) => merge(into, from),
            _ => {
                into.insert(key.clone(), value.clone());
            }
        }
    }
}

/// The hash of the built-in sources, then every file with the hash of its bytes:
/// those `files.toml` lists, and `files.toml` itself, which does not list itself.
fn written(project: &Path) -> Result<Vec<String>, String> {
    let read = |file: &str| -> Result<String, String> {
        let path = project.join(file);
        fs::read_to_string(&path).map_err(|error| failed(&path, &error))
    };
    let parse = |file: &str, text: &str| -> Result<Table, String> {
        text.parse().map_err(|error| format!("{file}: {error}"))
    };
    let answers = parse(ANSWERS, &read(ANSWERS)?)?;
    let record = read(RECORD)?;
    let files = parse(RECORD, &record)?;
    let missing = || "the project does not record what was written".to_owned();
    let generator = answers.get("generator").ok_or_else(missing)?;
    let text = |value: Option<&Value>| -> Result<String, String> {
        let value = value.and_then(Value::as_str);
        value.map(str::to_owned).ok_or_else(missing)
    };
    let mut lines = vec![format!("catalog {}", text(generator.get("catalog"))?)];
    let written = files.get("file").and_then(Value::as_array);
    for file in written.ok_or_else(missing)? {
        let (hash, path) = (text(file.get("sha256"))?, text(file.get("path"))?);
        lines.push(format!("{hash}  {path}"));
    }
    lines.push(format!("{}  {RECORD}", collect::sha256(record.as_bytes())));
    Ok(lines)
}

fn failed(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}

#[cfg(test)]
mod tests;
