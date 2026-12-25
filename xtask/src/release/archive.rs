//! One archive of a release: the command built for a system, tried there, and
//! packed with the licenses of what it holds.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::release::{collect, licenses, notices, sbom};
use crate::{locks, tools};

/// The systems a release is built for, as Rust names them.
pub const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-musl",
    "aarch64-unknown-linux-musl",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

/// The name of the archive, without and with its ending.
pub fn name(target: &str, version: &str) -> (String, String) {
    let directory = format!("scaffold-{version}-{target}");
    let ending = if target.contains("windows") {
        "zip"
    } else {
        "tar.gz"
    };
    let file = format!("{directory}.{ending}");
    (directory, file)
}

/// The name of the bill of materials of an archive. It is not the name of the
/// archive with an ending, which a search for that name would find too.
pub fn bill(target: &str, version: &str) -> String {
    format!("{}.cdx.json", name(target, version).0)
}

/// Puts what an archive holds into a directory.
pub fn stage(
    root: &Path,
    toolchain: &Path,
    target: &str,
    command: &Path,
    licenses: &str,
    directory: &Path,
) -> Result<(), String> {
    fs::create_dir_all(directory).map_err(|error| failed(directory, &error))?;
    let command_name = command.file_name().ok_or("the command has no name")?;
    let copies = [
        (command.to_path_buf(), directory.join(command_name)),
        (root.join("LICENSE"), directory.join("LICENSE")),
        // What the templates built into the command took from elsewhere.
        (
            root.join("THIRD_PARTY_NOTICES.md"),
            directory.join("THIRD_PARTY_NOTICES.md"),
        ),
    ];
    for (from, to) in copies {
        fs::copy(&from, to).map_err(|error| failed(&from, &error))?;
    }
    let to = directory.join("THIRD_PARTY_LICENSES.txt");
    fs::write(&to, licenses).map_err(|error| failed(&to, &error))?;
    notices::write(root, toolchain, target, directory)
}

/// Builds the command for `target`, which has to be the system this runs on,
/// tries it, and packs it into `output`.
pub fn package(root: &Path, target: &str, output: &Path) -> Result<(), String> {
    if !TARGETS.contains(&target) {
        return Err(format!("`{target}` is not one of {}", TARGETS.join(", ")));
    }
    let version = env!("CARGO_PKG_VERSION");
    let work = tools::build_directory(root).join("release-archives");
    let work = work.join(target);
    locks::remove(&work)?;
    fs::create_dir_all(&work).map_err(|error| failed(&work, &error))?;
    fs::create_dir_all(output).map_err(|error| failed(output, &error))?;
    // `tar` runs in the work directory, so it needs the whole path.
    let output = std::path::absolute(output).map_err(|error| failed(output, &error))?;

    let built = build(root, target)?;
    let said = said(Command::new(&built).arg("--version"))?;
    let expected = format!("scaffold {version}");
    if said.trim_end() != expected {
        let said = said.trim_end();
        return Err(format!("the command says `{said}`, not `{expected}`"));
    }
    println!("{target}: {expected}");
    record(&built, &work, &output.join(collect::project_file(target)))?;

    let (directory, file) = name(target, version);
    let metadata = licenses::metadata(root, target)?;
    let licenses = licenses::text(&metadata)?;
    let toolchain = notices::toolchain(root)?;
    let staged = work.join(&directory);
    stage(root, &toolchain, target, &built, &licenses, &staged)?;
    pack(&work, &directory, &output.join(&file), target)?;
    let to = output.join(bill(target, version));
    fs::write(&to, sbom::text(&metadata, version)?).map_err(|error| failed(&to, &error))?;
    println!("{}", output.join(&file).display());
    Ok(())
}

fn build(root: &Path, target: &str) -> Result<PathBuf, String> {
    let mut build = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    build.args(["build", "--release", "--locked", "-p", "scaffold-cli"]);
    build.args(["--target", target]);
    // A tester's Windows need not have the C runtime of Visual C++.
    if target.ends_with("windows-msvc") {
        let system = target.replace('-', "_").to_uppercase();
        let flags = format!("CARGO_TARGET_{system}_RUSTFLAGS");
        build.env(flags, "-Ctarget-feature=+crt-static");
    }
    tools::run(root, build)?;
    let program = if target.contains("windows") {
        "scaffold.exe"
    } else {
        "scaffold"
    };
    let release = tools::build_directory(root).join(target).join("release");
    Ok(release.join(program))
}

/// Creates the projects that are compared between the systems with the built
/// command, and writes down what it wrote.
fn record(built: &Path, work: &Path, to: &Path) -> Result<(), String> {
    crate::release::projects::record(work, to, &|answers, directory| {
        let mut new = Command::new(built);
        new.arg("new").arg(directory).arg("--answers").arg(answers);
        said(&mut new).map(drop)
    })
}

/// Packs `directory` of `work`, and reads back what the archive holds.
pub fn pack(work: &Path, directory: &str, to: &Path, target: &str) -> Result<(), String> {
    let mut pack = Command::new(tar());
    // `-a` takes the format from the ending of the name.
    pack.args(["-a", "-cf"]).arg(to).arg(directory);
    tools::run(work, pack)?;
    let listed = said(Command::new(tar()).arg("-tf").arg(to))?;
    notices::check(&listed, directory, target)
}

fn tar() -> PathBuf {
    // On Windows the `tar` of Git, which makes no zip, can come first.
    std::env::var_os("SystemRoot")
        .filter(|_| cfg!(windows))
        .map_or_else(
            || PathBuf::from("tar"),
            |system| PathBuf::from(system).join("System32").join("tar.exe"),
        )
}

/// What a command printed, when it succeeded.
fn said(command: &mut Command) -> Result<String, String> {
    let shown = format!("{command:?}");
    let output = command
        .output()
        .map_err(|error| format!("could not start {shown}: {error}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{shown} exited with {}: {error}", output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn failed(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    /// A library in a directory of its own, with these files.
    fn library(root: &Path, name: &str, files: &[&str]) -> Value {
        let directory = root.join(name);
        fs::create_dir_all(&directory).expect("a directory");
        for file in files {
            fs::write(directory.join(file), format!("{file} of {name}\n")).expect("written");
        }
        json!({
            "id": name,
            "name": name,
            "version": "1.0.0",
            "license": "MIT",
            "source": "registry",
            "manifest_path": directory.join("Cargo.toml"),
        })
    }

    fn metadata(root: &Path, unlicensed: bool) -> Value {
        let own = json!({ "id": "own", "name": "scaffold-cli", "source": null });
        let needs = |id: &str, kind: Value| json!({ "pkg": id, "dep_kinds": [{ "kind": kind }] });
        let files: &[&str] = if unlicensed { &[] } else { &["COPYING"] };
        json!({
            "packages": [
                own,
                library(root, "direct", &["LICENSE-MIT", "README.md", "LICENSE-APACHE"]),
                library(root, "indirect", files),
                library(root, "for-tests", &["LICENSE"]),
            ],
            "resolve": { "nodes": [
                {
                    "id": "own",
                    "deps": [needs("direct", Value::Null), needs("for-tests", json!("dev"))],
                },
                { "id": "direct", "deps": [needs("indirect", Value::Null)] },
                { "id": "indirect", "deps": [] },
                { "id": "for-tests", "deps": [] },
            ] },
        })
    }

    /// Scenario: release: Licenses in the archive
    #[test]
    fn an_archive_holds_the_command_and_the_licenses_of_what_is_in_it() {
        let root = tempfile::tempdir().expect("a directory");
        let text = licenses::text(&metadata(root.path(), false)).expect("each has one");
        for part in [
            "direct 1.0.0 (MIT)",
            "LICENSE-APACHE of direct",
            "LICENSE-MIT of direct",
            "COPYING of indirect",
        ] {
            assert!(text.contains(part), "no `{part}` in {text}");
        }
        assert!(!text.contains("for-tests"), "{text}");
        assert!(!text.contains("README.md"), "{text}");

        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let command = root.path().join("scaffold");
        fs::write(&command, "a command").expect("written");
        let directory = root.path().join("staged");
        let toolchain = notices::toolchain(&repository).expect("a toolchain");
        let target = "x86_64-apple-darwin";
        stage(&repository, &toolchain, target, &command, &text, &directory).expect("staged");
        let mut held: Vec<String> = fs::read_dir(&directory)
            .expect("staged")
            .map(|entry| entry.expect("an entry").file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        held.sort();
        assert_eq!(
            held,
            [
                "LICENSE",
                "RUST_STANDARD_LIBRARY.html",
                "RUST_STANDARD_LIBRARY_LICENSES.txt",
                "THIRD_PARTY_LICENSES.txt",
                "THIRD_PARTY_NOTICES.md",
                "scaffold"
            ]
        );
    }

    #[test]
    fn a_library_without_a_license_file_stops_the_release() {
        let root = tempfile::tempdir().expect("a directory");
        let refused = licenses::text(&metadata(root.path(), true)).expect_err("none");
        assert!(refused.contains("indirect"), "{refused}");
    }

    #[test]
    fn windows_gets_a_zip() {
        assert_eq!(
            name("x86_64-pc-windows-msvc", "1.0.0").1,
            "scaffold-1.0.0-x86_64-pc-windows-msvc.zip"
        );
        assert_eq!(
            name("aarch64-apple-darwin", "1.0.0").1,
            "scaffold-1.0.0-aarch64-apple-darwin.tar.gz"
        );
    }
}
