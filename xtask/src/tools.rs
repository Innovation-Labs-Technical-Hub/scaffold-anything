//! Steps that call external tools: `cargo`, `cargo-deny` and `OpenSpec`.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The build directory of Cargo, which Git ignores.
pub fn build_directory(root: &Path) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), |d| root.join(d))
}

pub fn fmt(root: &Path) -> Result<(), String> {
    run(root, cargo(&["fmt", "--all", "--check"]))
}

pub fn clippy(root: &Path) -> Result<(), String> {
    run(
        root,
        cargo(&[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ]),
    )
}

pub fn test(root: &Path) -> Result<(), String> {
    run(root, cargo(&["test", "--workspace", "--locked"]))
}

/// Runs the tests of this crate that need something prepared, which the
/// variable names, one after another.
pub fn ignored_tests(root: &Path, name: &str, prepared: (&str, &Path)) -> Result<(), String> {
    let mut command = cargo(&["test", "--locked", "-p", "xtask", "--test", name]);
    command.args(["--", "--ignored", "--test-threads=1"]);
    command.env(prepared.0, prepared.1);
    run(root, command)
}

pub fn deny(root: &Path) -> Result<(), String> {
    let mut command = cargo(&["deny", "--locked", "check"]);
    command.env("CARGO_TERM_COLOR", "never");
    run(root, command).map_err(|e| {
        format!("{e}\ncargo-deny is required: see CONTRIBUTING.md for the pinned version")
    })
}

pub fn spec(root: &Path) -> Result<(), String> {
    let bin = root.join("node_modules/.bin").join(if cfg!(windows) {
        "openspec.cmd"
    } else {
        "openspec"
    });
    if !bin.is_file() {
        return Err("OpenSpec is not installed: run `npm ci` once at the root".into());
    }
    let mut command = Command::new(bin);
    command
        .args(["validate", "--all", "--strict", "--no-interactive"])
        .env("OPENSPEC_TELEMETRY", "0")
        .env("DO_NOT_TRACK", "1");
    run(root, command)
}

fn cargo(args: &[&str]) -> Command {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command.args(args);
    command
}

pub fn run(root: &Path, mut command: Command) -> Result<(), String> {
    let shown = format!("{command:?}");
    let status = command
        .current_dir(root)
        .status()
        .map_err(|e| format!("could not start {shown}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{shown} exited with {status}"))
    }
}
