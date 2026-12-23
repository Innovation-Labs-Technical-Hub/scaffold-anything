//! Behavior of the `scaffold` binary as a user sees it.

use std::process::{Command, Output};

fn scaffold(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_scaffold"))
        .args(args)
        .output()
        .expect("the scaffold binary runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8")
}

#[test]
fn version_prints_the_command_name_and_the_package_version() {
    let output = scaffold(&["--version"]);

    assert!(output.status.success());
    assert_eq!(
        stdout(&output),
        format!("scaffold {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_describes_the_tool_and_its_options() {
    let output = scaffold(&["--help"]);
    let text = stdout(&output);

    assert!(output.status.success());
    assert!(text.contains("Create a monorepo for the stack you choose"));
    assert!(text.contains("Usage: scaffold"));
    assert!(text.contains("--version"));
    assert!(text.contains("--help"));
    assert!(text.contains("new"));
    assert!(text.contains("doctor"));
}

#[test]
fn help_of_new_names_every_option_and_exit_code() {
    let output = scaffold(&["new", "--help"]);
    let text = stdout(&output);
    for part in [
        "--default",
        "--answers <FILE>",
        "--dry-run",
        "3 done, but files",
    ] {
        assert!(text.contains(part), "no `{part}` in {text}");
    }
}

#[test]
fn defaults_and_an_answers_file_exclude_each_other() {
    let output = scaffold(&["new", "demo", "--default", "--answers", "scaffold.toml"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn running_without_arguments_shows_help_and_fails() {
    let output = scaffold(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("Usage: scaffold"));
}

#[test]
fn an_unknown_option_is_refused_with_a_usage_hint() {
    let output = scaffold(&["--no-such-option"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("--no-such-option"));
    assert_eq!(stdout(&output), "");
}
