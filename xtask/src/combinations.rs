//! Creates every tested combination of the real templates and runs the checks
//! its modules declare, without the `scaffold` command anywhere near.

use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

use crate::{locks, templates, tools};

/// Below the build directory of Cargo.
const DIRECTORY: &str = "combinations";

pub fn run(root: &Path) -> Result<(), String> {
    let directory = tools::build_directory(root).join(DIRECTORY);
    let path = path_without_scaffold();
    for templates in templates::load(root)? {
        if templates.name == templates::FIXTURES {
            continue; // They name packages that do not exist.
        }
        for (id, answers) in templates::combinations(&templates)? {
            let target = directory.join(&id);
            locks::remove(&target)?;
            let tree = templates.engine.generate(&answers);
            let tree = tree.map_err(|error| format!("{id}: {error}"))?;
            locks::write(&tree, &target).map_err(|error| format!("{id}: {error}"))?;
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
    println!("--> what the checks of a project must refuse");
    tools::ignored_tests(root, "generated", ("SCAFFOLD_COMBINATIONS", &directory))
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
