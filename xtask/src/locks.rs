//! Writes the sample project of a combination, and makes the lock files the
//! catalog stores from it.

use std::fs;
use std::path::Path;
use std::process::Command;

use scaffold_plan::{Plan, Target};
use scaffold_questions::Choices;
use scaffold_tree::Tree;

use crate::templates::{self, Templates};
use crate::tools;

const STORE: &str = "catalog/locks";

/// The command that makes a lock file and installs nothing.
fn maker(file: &str) -> Result<&'static [&'static str], String> {
    match file {
        "bun.lock" => Ok(&["bun", "install", "--lockfile-only", "--ignore-scripts"]),
        _ => Err(format!("no command is known that makes `{file}`")),
    }
}

/// Writes a combination with the sample identity into a new directory: the
/// project the module sources are parts of.
pub fn sample(root: &Path, combination: &str, directory: &str) -> Result<(), String> {
    let templates = real(root)?;
    let (_, choices) = templates
        .engine
        .combinations()?
        .into_iter()
        .find(|(id, _)| id == combination)
        .ok_or_else(|| format!("no combination is called `{combination}`"))?;
    let tree = compose(&templates, &choices)?;
    write(&tree, &root.join(directory))
}

/// Writes a combination into a new directory, as somebody who gave these
/// answers would get it.
pub fn project(root: &Path, combination: &str, directory: &str) -> Result<(), String> {
    let templates = real(root)?;
    let (_, answers) = templates::combinations(&templates)?
        .into_iter()
        .find(|(id, _)| id == combination)
        .ok_or_else(|| format!("no combination is called `{combination}`"))?;
    let tree = templates.engine.generate(&answers);
    let tree = tree.map_err(|error| error.to_string())?;
    write(&tree, &root.join(directory))
}

/// Makes the stored lock files anew. What a stored one holds is kept as long
/// as the manifests still ask for it.
pub fn update(root: &Path) -> Result<(), String> {
    let work = tools::build_directory(root).join("locks");
    remove(&work)?;
    let mut templates = real(root)?;
    for (id, choices) in templates.engine.combinations()? {
        let tree = compose(&templates, &choices)?;
        for file in templates.engine.missing_lock_files(|name| tree.has(name)) {
            println!("--> {id}: {file}");
            let directory = work.join(&id);
            write(&tree, &directory)?;
            let stored = root.join(STORE).join(&id).join(&file);
            if stored.exists() {
                fs::copy(&stored, directory.join(&file)).map_err(|e| shown(&stored, &e))?;
            }
            let (program, arguments) = maker(&file)?.split_first().ok_or("no command")?;
            let mut command = Command::new(program);
            command.args(arguments);
            tools::run(&directory, command)?;
            if let Some(parent) = stored.parent() {
                fs::create_dir_all(parent).map_err(|e| shown(parent, &e))?;
            }
            fs::copy(directory.join(&file), &stored).map_err(|e| shown(&stored, &e))?;
            // The next combination may need the same one.
            templates = real(root)?;
        }
    }
    Ok(())
}

fn real(root: &Path) -> Result<Templates, String> {
    let mut all = templates::load(root)?;
    let index = all.iter().position(|t| t.name == templates::REAL);
    index
        .map(|index| all.swap_remove(index))
        .ok_or_else(|| "the templates are missing".to_owned())
}

fn compose(templates: &Templates, choices: &Choices) -> Result<Tree, String> {
    let tree = templates.engine.sample(choices);
    tree.map_err(|error| error.to_string())
}

/// Writes a project into a directory that is new or empty.
pub fn write(tree: &Tree, directory: &Path) -> Result<(), String> {
    Target::inspect(directory)
        .and_then(|target| Plan::new(&target, tree))
        .and_then(|plan| plan.apply(&|| true))
        .map_err(|error| error.to_string())
}

/// Removes a directory below the build directory, if it is there.
pub fn remove(directory: &Path) -> Result<(), String> {
    match fs::remove_dir_all(directory) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(shown(directory, &error)),
        _ => Ok(()),
    }
}

fn shown(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}
