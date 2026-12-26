//! Repository tasks. `cargo xtask check` runs every check, in the order CI
//! runs them; each step can also run alone.

#![allow(clippy::print_stdout, clippy::print_stderr)] // A task runner reports to the terminal.

mod agents;
mod boundaries;
mod combinations;
mod documents;
mod golden;
mod hygiene;
mod locks;
mod propose;
mod release;
mod scenarios;
mod site;
mod templates;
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
  spec           Validate OpenSpec specs and changes, strictly
  scenarios      Check that a test names every scenario of the specs
  boundaries     Check what the crates may depend on and use
  docs           Build the documentation site and follow every link of it;
                 needs its packages in docs/
  docs browser   Build it and read it in a real browser: requests, search,
                 narrow screens and the keyboard; needs the browser of
                 docs/, so `check` leaves it to CI
  catalog        Check the modules, the versions and the tested combinations
  matrix         Compose every possible combination and check its documents
  golden         Compare the tested combinations with their stored output
  golden update  Store their output anew, to be reviewed as a diff
  locks update   Make the stored lock files anew, for changed manifests
  sample <combination> <directory>
                 Write the project the modules are the source of, to work in
  project <combination> <directory>
                 Write a tested combination as a user gets it, also with
                 options that are held back
  combinations   Create the tested combinations and run their own checks
  browser <project>
                 Use the web app of an installed project in a real browser;
                 needs its containers, so `check` leaves it to CI
  images <project>
                 The same with its images, started by its profile `app`
  restarts <project>
                 Change the libraries of a project in development and expect
                 its services to restart; needs a PostgreSQL server
  catalog propose [--major]
                 Look for newer versions and write them into the catalog
  release <step> Decide on and make a release; without a step it lists them";

type Step = fn(&Path) -> Result<(), String>;

const CHECKS: &[(&str, Step)] = &[
    ("hygiene", hygiene::run),
    ("fmt", tools::fmt),
    ("clippy", tools::clippy),
    ("test", tools::test),
    ("deny", tools::deny),
    ("agents check", agents::check),
    ("spec", tools::spec),
    ("scenarios", scenarios::run),
    ("boundaries", boundaries::run),
    ("docs", site::run),
    ("catalog", templates::catalog),
    ("matrix", templates::matrix),
    ("golden", golden::check),
    ("combinations", combinations::run),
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
        ["release", step @ ..] => release::run(&root, step),
        ["docs", "browser"] => site::browser(&root),
        ["agents", "sync"] => agents::sync(&root),
        ["agents", "check"] => agents::check(&root),
        ["golden", "update"] => golden::update(&root),
        ["locks", "update"] => locks::update(&root),
        ["sample", combination, directory] => locks::sample(&root, combination, directory),
        ["project", combination, directory] => locks::project(&root, combination, directory),
        [name @ ("browser" | "images" | "restarts"), project] => {
            used(&root, name, Path::new(project))
        }
        ["catalog", "propose"] => propose::run(&root, false),
        ["catalog", "propose", "--major"] => propose::run(&root, true),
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

/// Runs the tests that use a project a person has set up.
fn used(root: &Path, name: &str, project: &Path) -> Result<(), String> {
    let project = project
        .canonicalize()
        .map_err(|error| format!("{}: {error}", project.display()))?;
    tools::ignored_tests(root, name, ("SCAFFOLD_PROJECT", &project))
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
