//! Repository tasks. `cargo xtask check` runs every check, in the order CI
//! runs them; each step can also run alone.

#![allow(clippy::print_stdout, clippy::print_stderr)] // A task runner reports to the terminal.

mod agents;
mod hygiene;
mod tools;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: cargo xtask <task>

Tasks:
  check          Run every check below, stopping at the first failure
  hygiene        Repository rules: no home paths, file sizes, module names
  fmt            Check Rust formatting
  clippy         Lint Rust code, warnings are errors
  test           Run the Rust tests
  deny           Check dependencies: advisories, licenses, sources
  agents check   Check that agent files match their source
  agents sync    Regenerate agent files from their source
  spec           Validate OpenSpec specs and changes, strictly";

type Step = fn(&Path) -> Result<(), String>;

const CHECKS: &[(&str, Step)] = &[
    ("hygiene", hygiene::run),
    ("fmt", tools::fmt),
    ("clippy", tools::clippy),
    ("test", tools::test),
    ("deny", tools::deny),
    ("agents check", agents::check),
    ("spec", tools::spec),
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = repository_root();
    let result = match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["check"] => check_all(&root),
        ["agents", "sync"] => agents::sync(&root),
        ["agents", "check"] => agents::check(&root),
        [name] => match CHECKS.iter().find(|(step, _)| step == name) {
            Some((_, step)) => step(&root),
            None => Err(format!("unknown task `{name}`\n\n{USAGE}")),
        },
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn check_all(root: &Path) -> Result<(), String> {
    for (name, step) in CHECKS {
        println!("==> {name}");
        step(root).map_err(|message| format!("{name} failed: {message}"))?;
    }
    println!("All checks passed.");
    Ok(())
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}
