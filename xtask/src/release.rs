//! What a release is made of, and whether one may be made.

mod archive;
mod collect;
mod gate;
mod licenses;
mod page;
mod sbom;
#[cfg(test)]
mod workflow;

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

const USAGE: &str = "\
Usage: cargo xtask release <step>

Steps:
  gate <commit> [<tag>]  Refuse a commit that is not proven, or a tag of another
                         version; needs `gh`
  package <target> <directory>
                         Build the command for this system, try it and pack it
  collect <directory>    Check the archives of all systems, and write their
                         checksums, the notes and what the publishing job asks
                         of `gh`";

/// Runs a step of a release.
pub fn run(root: &Path, arguments: &[&str]) -> Result<(), String> {
    let version = env!("CARGO_PKG_VERSION");
    match arguments {
        ["gate", commit] => gate(root, commit, None),
        ["gate", commit, tag] => gate(root, commit, Some(tag)),
        ["package", target, directory] => archive::package(root, target, &root.join(directory)),
        ["collect", given] => {
            let directory = root.join(given);
            collect::assemble(&directory, version)?;
            let write = |file: &str, content: String| {
                let to = directory.join(file);
                fs::write(&to, content).map_err(|error| format!("{}: {error}", to.display()))
            };
            write(page::NOTES, page::notes(version)?)?;
            // The gate refuses any other tag for this version.
            let asked = page::publication(&format!("v{version}"), given, version);
            write(page::PUBLICATION, asked.join("\n") + "\n")
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: release: Publishing without building
    #[test]
    fn collecting_writes_arguments_that_name_files_of_the_release() {
        let root = tempfile::tempdir().expect("a directory");
        let dist = root.path().join("dist");
        fs::create_dir(&dist).expect("made");
        let version = env!("CARGO_PKG_VERSION");
        for target in archive::TARGETS {
            for file in [
                archive::name(target, version).1,
                archive::bill(target, version),
                collect::project_file(target),
            ] {
                fs::write(dist.join(file), "abc").expect("written");
            }
        }

        run(root.path(), &["collect", "dist"]).expect("collected");

        let asked = fs::read_to_string(dist.join(page::PUBLICATION)).expect("the arguments");
        let asked: Vec<&str> = asked.lines().collect();
        assert_eq!(asked[0], format!("v{version}"));
        let files: Vec<&&str> = asked.iter().filter(|a| a.starts_with("dist/")).collect();
        // The notes, six archives, six bills and the checksums.
        assert_eq!(files.len(), 14, "{asked:?}");
        for file in files {
            assert!(root.path().join(file).is_file(), "no {file}");
        }
    }
}
