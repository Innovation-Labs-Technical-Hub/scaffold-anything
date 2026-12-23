//! What a person is told when a project has no tested lock file.

use std::fs;
use std::process::{Command, Output};

use tempfile::TempDir;

fn run(space: &TempDir, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_scaffold-fixtures"))
        .args(arguments)
        .current_dir(space.path())
        .output()
        .expect("the program runs")
}

/// Scenario: catalog: Answers without a stored lock file
#[test]
fn a_project_without_a_tested_lock_file_is_told_about_before_and_after() {
    let space = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a directory");
    let answers = "schema = 1\nplatforms = [\"backend\"]\n";
    fs::write(space.path().join("answers.toml"), answers).expect("written");
    let ran = run(&space, &["new", "demo", "--answers", "answers.toml"]);
    let shown = String::from_utf8_lossy(&ran.stdout);
    let at = |part: &str| {
        shown
            .find(part)
            .unwrap_or_else(|| panic!("no `{part}` in {shown}"))
    };
    assert!(at("has no tested bun.lock") < at("Created demo"));
    assert!(at("Created demo") < at("commit the bun.lock that appears"));
    assert!(!space.path().join("demo/bun.lock").exists());
    let readme = fs::read_to_string(space.path().join("demo/README.md")).expect("readable");
    assert!(readme.contains("commit `bun.lock`"));

    let ran = run(&space, &["new", "tested", "--default"]);
    assert!(!String::from_utf8_lossy(&ran.stdout).contains("bun.lock appears"));
    assert!(space.path().join("tested/bun.lock").is_file());
}
