//! Creates every tested combination of the real templates and runs the checks
//! its modules declare, without the `scaffold` command anywhere near.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Command;

use scaffold_plan::{Plan, Target};

use crate::templates;

/// Below the build directory of Cargo, which Git ignores.
const DIRECTORY: &str = "combinations";

pub fn run(root: &Path) -> Result<(), String> {
    let build = env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), Into::into);
    let directory = build.join(DIRECTORY);
    let path = path_without_scaffold();
    for templates in templates::load(root)? {
        if templates.name == "fixtures" {
            continue; // They name packages that do not exist.
        }
        for (id, answers) in templates::combinations(&templates)? {
            let target = directory.join(&id);
            match fs::remove_dir_all(&target) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(format!("{}: {error}", target.display()));
                }
                _ => {}
            }
            let tree = templates.engine.generate(&answers);
            let tree = tree.map_err(|error| format!("{id}: {error}"))?;
            Target::inspect(&target)
                .and_then(|found| Plan::new(&found, &tree))
                .and_then(|plan| plan.apply(&|| true))
                .map_err(|error| format!("{id}: {error}"))?;
            let answered = templates.engine.questions().resolve(&answers.choices);
            let answered = answered.map_err(|error| error.to_string())?;
            let placed = templates.engine.select(&answered);
            for placed in placed.map_err(|error| error.to_string())? {
                for check in &placed.module.manifest.checks {
                    println!("--> {id}: {} ({})", check.name, placed.module.id());
                    run_check(&target, &check.run, &path)
                        .map_err(|error| format!("{id}: {}: {error}", check.name))?;
                }
            }
        }
    }
    Ok(())
}

fn run_check(target: &Path, command: &[String], path: &OsString) -> Result<(), String> {
    let Some((program, arguments)) = command.split_first() else {
        return Err("the check has no command".to_owned());
    };
    let status = Command::new(program)
        .args(arguments)
        .current_dir(target)
        .envs([("PATH", path)])
        .status()
        .map_err(|error| format!("could not start `{program}`: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{}` ended with {status}", command.join(" ")))
    }
}

/// The search path without directories that hold the command, so that a
/// project which needs it fails here.
fn path_without_scaffold() -> OsString {
    let path = env::var_os("PATH").unwrap_or_default();
    let without = env::split_paths(&path).filter(|directory| {
        !["scaffold", "scaffold.exe"]
            .iter()
            .any(|n| directory.join(n).exists())
    });
    env::join_paths(without).unwrap_or(path)
}
