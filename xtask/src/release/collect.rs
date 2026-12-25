//! The archives of all systems as one release: each is there with its bill of
//! materials, their commands wrote the same project, and `SHA256SUMS` names them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::release::archive::{self, TARGETS};

/// The file of the checksums.
pub const SUMS: &str = "SHA256SUMS";

/// The file that records the project the command of a system wrote.
pub fn project_file(target: &str) -> String {
    format!("project-{target}.txt")
}

/// Checks the archives in `directory` and writes their checksums there.
pub fn assemble(directory: &Path, version: &str) -> Result<(), String> {
    let read =
        |file: &str| fs::read(directory.join(file)).map_err(|error| format!("{file}: {error}"));
    let mut sums = BTreeMap::new();
    let mut first: Option<(&str, String)> = None;
    for target in TARGETS {
        let (_, archive) = archive::name(target, version);
        for file in [archive, archive::bill(target, version)] {
            let sum = sha256(&read(&file)?);
            sums.insert(file, sum);
        }
        let project = String::from_utf8_lossy(&read(&project_file(target))?).into_owned();
        match &first {
            None => first = Some((target, project)),
            Some((other, expected)) if *expected != project => {
                return Err(format!(
                    "the command of {target} wrote another project than that of {other}:\n{}",
                    differences(expected, &project)
                ));
            }
            Some(_) => {}
        }
    }
    // The form `sha256sum` and `shasum` read, in the order of the names.
    let sums = sums.iter().fold(String::new(), |mut lines, (file, sum)| {
        let _ = writeln!(lines, "{sum}  {file}");
        lines
    });
    let to = directory.join(SUMS);
    fs::write(&to, sums).map_err(|error| format!("{}: {error}", to.display()))
}

/// The SHA-256 of `bytes` in hexadecimal.
pub(crate) fn sha256(bytes: &[u8]) -> String {
    let mut sum = String::new();
    for byte in Sha256::digest(bytes) {
        let _ = write!(sum, "{byte:02x}");
    }
    sum
}

/// The lines only one of the two has.
fn differences(expected: &str, found: &str) -> String {
    let only = |one: &str, other: &str, mark: &str| -> Vec<String> {
        let other: BTreeSet<&str> = other.lines().collect();
        one.lines()
            .filter(|line| !other.contains(line))
            .map(|line| format!("{mark} {line}"))
            .collect()
    };
    let mut lines = only(expected, found, "-");
    lines.extend(only(found, expected, "+"));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The SHA-256 of `abc`, from the standard that defines it.
    const OF_ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn built() -> tempfile::TempDir {
        let directory = tempfile::tempdir().expect("a directory");
        for target in TARGETS {
            let archive = directory.path().join(archive::name(target, "1.0.0").1);
            fs::write(archive, "abc").expect("written");
            let bill = directory.path().join(archive::bill(target, "1.0.0"));
            fs::write(bill, "abc").expect("written");
            let project = directory.path().join(project_file(target));
            fs::write(project, "catalog f0\nab  README.md\n").expect("written");
        }
        directory
    }

    /// Scenario: release: Download and check
    #[test]
    fn the_checksums_name_every_archive() {
        let directory = built();
        assemble(directory.path(), "1.0.0").expect("complete");
        let sums = fs::read_to_string(directory.path().join(SUMS)).expect("written");
        let mut expected: Vec<String> = TARGETS
            .iter()
            .flat_map(|target| {
                let archive = archive::name(target, "1.0.0").1;
                [archive, archive::bill(target, "1.0.0")]
            })
            .map(|file| format!("{OF_ABC}  {file}\n"))
            .collect();
        expected.sort_by(|a, b| a.split_at(64).1.cmp(b.split_at(64).1));
        assert_eq!(sums, expected.concat());
    }

    /// Scenario: release: One system writes something else
    #[test]
    fn a_system_that_writes_other_bytes_stops_the_release() {
        let directory = built();
        let other = directory
            .path()
            .join(project_file("x86_64-pc-windows-msvc"));
        fs::write(other, "catalog f0\ncd  README.md\n").expect("written");
        let refused = assemble(directory.path(), "1.0.0").expect_err("differs");
        assert!(refused.contains("x86_64-pc-windows-msvc"), "{refused}");
        assert!(refused.contains("README.md"), "{refused}");
        assert!(!directory.path().join(SUMS).exists());
    }

    /// Scenario: release: Bill of materials
    #[test]
    fn a_missing_bill_of_materials_stops_the_release() {
        let directory = built();
        let gone = archive::bill("x86_64-apple-darwin", "1.0.0");
        fs::remove_file(directory.path().join(&gone)).expect("removed");
        let refused = assemble(directory.path(), "1.0.0").expect_err("missing");
        assert!(refused.contains(&gone), "{refused}");
    }

    #[test]
    fn a_missing_archive_stops_the_release() {
        let directory = built();
        let gone = archive::name("aarch64-apple-darwin", "1.0.0").1;
        fs::remove_file(directory.path().join(&gone)).expect("removed");
        let refused = assemble(directory.path(), "1.0.0").expect_err("missing");
        assert!(refused.contains(&gone), "{refused}");
    }
}
