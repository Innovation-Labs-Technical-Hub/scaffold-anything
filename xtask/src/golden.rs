//! The output of every tested combination, stored as text. A change of a
//! module or of the engine shows in a review what it does to a project.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use scaffold_tree::Tree;

use crate::templates;

const DIRECTORY: &str = "golden";
const LOCK_FILES: &[&str] = &["package-lock.json", "bun.lock"];
const LOCK_FILE_LINES: usize = 9;

pub fn check(root: &Path) -> Result<(), String> {
    let expected = outputs(root)?;
    let mut problems = Vec::new();
    for (name, text) in &expected {
        let stored = fs::read_to_string(root.join(DIRECTORY).join(name)).unwrap_or_default();
        if stored != *text {
            let line = stored.lines().zip(text.lines()).position(|(a, b)| a != b);
            let line = line.map_or_else(
                || stored.lines().count().min(text.lines().count()) + 1,
                |line| line + 1,
            );
            problems.push(format!(
                "{DIRECTORY}/{name}:{line}: the output is different now"
            ));
        }
    }
    for name in stored_names(root)? {
        if !expected.contains_key(&name) {
            problems.push(format!("{DIRECTORY}/{name}: no combination has this name"));
        }
    }
    if problems.is_empty() {
        return Ok(());
    }
    problems
        .push("If that is intended, run `cargo xtask golden update` and review the diff.".into());
    Err(problems.join("\n"))
}

pub fn update(root: &Path) -> Result<(), String> {
    let outputs = outputs(root)?;
    let directory = root.join(DIRECTORY);
    let failed = |error: std::io::Error| format!("{DIRECTORY}: {error}");
    fs::create_dir_all(&directory).map_err(failed)?;
    for name in stored_names(root)? {
        if !outputs.contains_key(&name) {
            fs::remove_file(directory.join(&name)).map_err(failed)?;
        }
    }
    for (name, text) in outputs {
        fs::write(directory.join(name), text).map_err(failed)?;
    }
    Ok(())
}

fn stored_names(root: &Path) -> Result<Vec<String>, String> {
    let Ok(entries) = fs::read_dir(root.join(DIRECTORY)) else {
        return Ok(Vec::new());
    };
    entries
        .map(|entry| {
            let entry = entry.map_err(|error| format!("{DIRECTORY}: {error}"))?;
            Ok(entry.file_name().to_string_lossy().into_owned())
        })
        .collect()
}

fn outputs(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut outputs = BTreeMap::new();
    for templates in templates::load(root)? {
        let directory = if templates.name == templates::FIXTURES {
            templates::FIXTURES
        } else {
            ""
        };
        let sources =
            scaffold_sources::read(&root.join(directory)).map_err(|error| error.to_string())?;
        let sources: BTreeMap<Vec<u8>, String> = sources
            .into_iter()
            .rev()
            .map(|file| (file.bytes, file.path))
            .collect();
        for (id, answers) in templates::combinations(&templates)? {
            let tree = templates.engine.generate(&answers);
            let tree = tree.map_err(|error| format!("{id}: {error}"))?;
            // This hash changes with every edit of any module.
            let catalog = &templates.engine.generator().catalog;
            let text = shown(&tree, &sources).replace(catalog, "<hash of the templates>");
            outputs.insert(format!("{}-{id}.txt", templates.name), text);
        }
    }
    Ok(outputs)
}

/// Every file of a project: its path, the module that owns it, and its
/// content, or the source file it is an exact copy of.
fn shown(tree: &Tree, sources: &BTreeMap<Vec<u8>, String>) -> String {
    let mut text = String::new();
    for (path, file) in tree.iter() {
        let mode = if file.executable { ", executable" } else { "" };
        let _ = writeln!(text, "==> {path} ({}{mode})", file.owner);
        if let Some(source) = sources.get(&file.bytes) {
            let _ = writeln!(text, "    = {source}");
            continue;
        }
        let content = String::from_utf8_lossy(&file.bytes);
        // Only the name at the top of a lock file comes from the answers.
        let is_lock_file = LOCK_FILES.contains(&path.file_name());
        let shown = if is_lock_file {
            LOCK_FILE_LINES
        } else {
            usize::MAX
        };
        for line in content.split_inclusive('\n').take(shown) {
            // A missing line break at the end of a file is visible this way.
            let (line, end) = match line.strip_suffix('\n') {
                Some(line) => (line, ""),
                None => (line, " (no line break)"),
            };
            let _ = writeln!(text, "{}", format!("    {line}{end}").trim_end());
        }
        if is_lock_file {
            let _ = writeln!(text, "    ... {} lines", content.lines().count());
        }
    }
    text
}
