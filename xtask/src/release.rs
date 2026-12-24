//! What a release is made of, and whether one may be made.

mod gate;

use std::path::Path;
use std::process::Command;

use serde_json::Value;

const USAGE: &str = "\
Usage: cargo xtask release <step>

Steps:
  gate <commit> [<tag>]  Refuse a commit that is not proven, or a tag of another
                         version; needs `gh`";

/// Runs a step of a release.
pub fn run(root: &Path, arguments: &[&str]) -> Result<(), String> {
    match arguments {
        ["gate", commit] => gate(root, commit, None),
        ["gate", commit, tag] => gate(root, commit, Some(tag)),
        _ => Err(USAGE.to_owned()),
    }
}

fn gate(root: &Path, commit: &str, tag: Option<&str>) -> Result<(), String> {
    let mut refusals: Vec<String> = tag
        .and_then(|tag| gate::tag_refusal(tag, env!("CARGO_PKG_VERSION")))
        .into_iter()
        .collect();
    refusals.extend(gate::refusals(commit, &|path| ask(root, path))?);
    if refusals.is_empty() {
        println!("{commit} can be released");
        return Ok(());
    }
    let refusals = refusals.join("\n- ");
    Err(format!("refused to release {commit}:\n- {refusals}"))
}

/// Asks the API of GitHub. `gh` fills in the repository.
fn ask(root: &Path, path: &str) -> Result<Value, String> {
    let output = Command::new("gh")
        .args(["api", path])
        .current_dir(root)
        .output()
        .map_err(|error| format!("could not run gh: {error}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("`gh api {path}` failed: {error}"));
    }
    serde_json::from_slice(&output.stdout).map_err(|error| format!("{path}: {error}"))
}
