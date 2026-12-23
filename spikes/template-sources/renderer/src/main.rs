//! Spike renderer: turns a template source into a project for given answers.
//!
//! `rename <source> <out> <answers.toml>`: the source is a real project
//! written with a sample identity; `scaffold-module.toml` maps each sample
//! token to an answer. Contents and paths are renamed with the same table.
//! Afterwards no sample token may remain, or the render fails.
//!
//! `placeholders <source> <out> <answers.toml>`: the source holds
//! `{{ key }}` placeholders in contents and paths (the usual template style).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::Deserialize;

/// Directories that are build or install output, never template content.
const SKIPPED: &[&str] = &["node_modules", ".types", "scaffold-module.toml"];

/// Spellings of the sample identity that must not survive a render.
const SAMPLE_TOKENS: &[&str] = &["scaffold-sample", "scaffold_sample", "scaffoldsample"];

#[derive(Deserialize)]
struct Module {
    rename: Vec<Rename>,
}

#[derive(Deserialize)]
struct Rename {
    sample: String,
    answer: String,
}

#[derive(Deserialize)]
struct Answers {
    name: String,
    go_module: String,
    java_group: String,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [mode, source, out, answers] = args.as_slice() else {
        eprintln!("usage: renderer <rename|placeholders> <source> <out> <answers.toml>");
        return ExitCode::FAILURE;
    };
    let answers: Answers =
        toml::from_str(&fs::read_to_string(answers).expect("answers file")).expect("answers");
    let values = derive(&answers);
    let result = match mode.as_str() {
        "rename" => render_rename(Path::new(source), Path::new(out), &values),
        "placeholders" => render_placeholders(Path::new(source), Path::new(out), &values),
        _ => Err(format!("unknown mode {mode}")),
    };
    match result {
        Ok(count) => {
            println!("rendered {count} files into {out}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("render failed: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Every spelling of the project identity, derived from the answers.
fn derive(answers: &Answers) -> BTreeMap<&'static str, String> {
    let words: Vec<String> = answers
        .name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let pascal: String = words
        .iter()
        .map(|w| w[..1].to_ascii_uppercase() + &w[1..])
        .collect();
    let flat = words.concat();
    let java_package = format!("{}.{flat}", answers.java_group);
    BTreeMap::from([
        ("slug", words.join("-")),
        ("pascal", pascal),
        ("flat", flat),
        ("go_module", answers.go_module.clone()),
        ("java_package_path", java_package.replace('.', "/")),
        ("java_package", java_package),
    ])
}

fn fill(template: &str, values: &BTreeMap<&str, String>, open: &str, close: &str) -> String {
    let mut text = template.to_owned();
    for (key, value) in values {
        text = text.replace(&format!("{open}{key}{close}"), value);
    }
    text
}

fn render_rename(
    source: &Path,
    out: &Path,
    values: &BTreeMap<&str, String>,
) -> Result<usize, String> {
    let module: Module = toml::from_str(
        &fs::read_to_string(source.join("scaffold-module.toml")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mut table: Vec<(String, String)> = module
        .rename
        .into_iter()
        .map(|r| (r.sample, fill(&r.answer, values, "{", "}")))
        .collect();
    table.sort_by_key(|(sample, _)| std::cmp::Reverse(sample.len()));
    let apply = |text: &str| {
        let mut text = text.to_owned();
        for (sample, answer) in &table {
            text = text.replace(sample.as_str(), answer);
        }
        text
    };
    let count = copy_tree(source, out, &apply)?;
    leftovers(out)?;
    Ok(count)
}

fn render_placeholders(
    source: &Path,
    out: &Path,
    values: &BTreeMap<&str, String>,
) -> Result<usize, String> {
    let apply = |text: &str| fill(text, values, "{{ ", " }}");
    copy_tree(source, out, &apply)
}

fn copy_tree(source: &Path, out: &Path, apply: &dyn Fn(&str) -> String) -> Result<usize, String> {
    let mut files = Vec::new();
    walk(source, Path::new(""), &mut files)?;
    if out.exists() {
        return Err(format!(
            "{} exists; the spike writes only new directories",
            out.display()
        ));
    }
    for relative in &files {
        let renamed = PathBuf::from(apply(&relative.to_string_lossy()));
        let target = out.join(renamed);
        fs::create_dir_all(target.parent().expect("parent")).map_err(|e| e.to_string())?;
        let bytes = fs::read(source.join(relative)).map_err(|e| e.to_string())?;
        match String::from_utf8(bytes) {
            Ok(text) => fs::write(&target, apply(&text)),
            Err(binary) => fs::write(&target, binary.into_bytes()),
        }
        .map_err(|e| e.to_string())?;
    }
    Ok(files.len())
}

fn walk(base: &Path, relative: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(base.join(relative))
        .map_err(|e| e.to_string())?
        .map(|e| e.map(|e| e.file_name()))
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    entries.sort();
    for name in entries {
        if SKIPPED.iter().any(|s| name == *s) {
            continue;
        }
        let path = relative.join(&name);
        if base.join(&path).is_dir() {
            walk(base, &path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// Fails when any spelling of the sample identity survived the render.
fn leftovers(out: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    walk(out, Path::new(""), &mut files)?;
    let mut found = Vec::new();
    for relative in files {
        let path_text = relative.to_string_lossy().to_ascii_lowercase();
        if SAMPLE_TOKENS.iter().any(|t| path_text.contains(t)) {
            found.push(format!("{}: in the path", relative.display()));
        }
        let Ok(text) = fs::read_to_string(out.join(&relative)) else {
            continue;
        };
        for (number, line) in text.lines().enumerate() {
            let lower = line.to_ascii_lowercase();
            if SAMPLE_TOKENS.iter().any(|t| lower.contains(t)) {
                found.push(format!(
                    "{}:{}: {}",
                    relative.display(),
                    number + 1,
                    line.trim()
                ));
            }
        }
    }
    if found.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the sample identity survived:\n  {}",
            found.join("\n  ")
        ))
    }
}
