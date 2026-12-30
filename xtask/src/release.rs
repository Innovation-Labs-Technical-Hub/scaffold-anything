//! What a release is made of, and whether one may be made.

pub(crate) mod archive;
mod collect;
mod counted;
pub(crate) mod first_use;
mod gate;
mod licenses;
mod news;
mod notices;
pub(crate) mod page;
mod projects;
mod sbom;
pub(crate) mod unreleased;
#[cfg(test)]
mod workflow;

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

pub(crate) const USAGE: &str = "\
Usage: cargo xtask release <step>

Steps:
  gate <commit> [<tag>]  Refuse a commit that is not proven, or whose pages have a
                         note about the next release, or a tag of another
                         version; needs `gh`
  package <target> <directory>
                         Build the command for this system, try it and pack it
  collect <directory>    Check the archives of all systems, and write their
                         checksums and the notes";

/// Runs a step of a release.
pub fn run(root: &Path, arguments: &[&str]) -> Result<(), String> {
    let version = env!("CARGO_PKG_VERSION");
    match arguments {
        ["gate", commit] => gate(root, commit, None),
        ["gate", commit, tag] => gate(root, commit, Some(tag)),
        ["package", target, directory] => archive::package(root, target, &root.join(directory)),
        ["collect", directory] => {
            let directory = root.join(directory);
            collect::assemble(&directory, version)?;
            let to = directory.join(page::NOTES);
            fs::write(&to, page::notes(version)?)
                .map_err(|error| format!("{}: {error}", to.display()))
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn gate(root: &Path, commit: &str, tag: Option<&str>) -> Result<(), String> {
    let mut refusals: Vec<String> = tag
        .and_then(|tag| gate::tag_refusal(tag, env!("CARGO_PKG_VERSION")))
        .into_iter()
        .collect();
    let verdict = gate::judge(commit, &|path| ask(root, path), &|path| {
        file(root, commit, path)
    })?;
    for jobs in &verdict.not_counted {
        println!("not counted, as all they prove is held back: {jobs}");
    }
    refusals.extend(verdict.refusals);
    if refusals.is_empty() {
        println!("{commit} can be released");
        return Ok(());
    }
    let refusals = refusals.join("\n- ");
    Err(format!("refused to release {commit}:\n- {refusals}"))
}

/// Asks the API of GitHub. `gh` fills in the repository.
fn ask(root: &Path, path: &str) -> Result<Value, String> {
    let answer = gh_api(root, &[path])?;
    serde_json::from_slice(&answer).map_err(|error| format!("{path}: {error}"))
}

/// A file of the repository as it is in `commit`, which may not be the one that
/// is checked out.
fn file(root: &Path, commit: &str, path: &str) -> Result<String, String> {
    let path = format!("repos/{{owner}}/{{repo}}/contents/{path}?ref={commit}");
    let raw = "Accept: application/vnd.github.raw+json";
    String::from_utf8(gh_api(root, &["--header", raw, &path])?)
        .map_err(|error| format!("{path}: {error}"))
}

fn gh_api(root: &Path, arguments: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("gh")
        .arg("api")
        .args(arguments)
        .current_dir(root)
        .output()
        .map_err(|error| format!("could not run gh: {error}"))?;
    if !output.status.success() {
        let asked = arguments.join(" ");
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("`gh api {asked}` failed: {error}"));
    }
    Ok(output.stdout)
}
