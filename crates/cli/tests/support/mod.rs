//! Runs the command in temporary directories and looks at what it left.

#![allow(dead_code)] // Each test file uses a part of it.

pub mod node;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;

use tempfile::TempDir;

pub const SCAFFOLD: &str = env!("CARGO_BIN_EXE_scaffold");

/// An empty directory below the build directory.
pub fn space() -> TempDir {
    tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a temporary directory")
}

/// What a run ended with and said.
#[derive(Debug)]
pub struct Ran {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl From<Output> for Ran {
    fn from(output: Output) -> Self {
        Self {
            code: output.status.code(),
            stdout: String::from_utf8(output.stdout).expect("UTF-8"),
            stderr: String::from_utf8(output.stderr).expect("UTF-8"),
        }
    }
}

/// Runs the command without a terminal.
pub fn scaffold(directory: &Path, arguments: &[&str]) -> Ran {
    Command::new(SCAFFOLD)
        .args(arguments)
        .current_dir(directory)
        .stdin(Stdio::null())
        .output()
        .expect("the command runs")
        .into()
}

/// Runs it and expects success.
pub fn done(directory: &Path, arguments: &[&str]) -> Ran {
    let ran = scaffold(directory, arguments);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran
}

/// A directory with a fresh project `demo`.
pub fn project() -> TempDir {
    let space = space();
    done(space.path(), &["new", "demo", "--default"]);
    space
}

/// A directory with a fresh project `demo` that has no app and no service.
pub fn project_without_a_platform() -> TempDir {
    let space = space();
    write(space.path(), "answers.toml", "schema = 1\nplatforms = []\n");
    done(space.path(), &["new", "demo", "--answers", "answers.toml"]);
    space
}

/// The answers the command stored in a project.
pub const ANSWERS: &str = ".scaffold/answers.toml";
/// What it recorded about every file it wrote.
const RECORD: &str = ".scaffold/files.toml";

/// The hash that was recorded for the stored answers.
fn recorded_hash(root: &Path) -> String {
    let record = read(root, RECORD);
    let start = format!("path = \"{ANSWERS}\"\nsha256 = \"");
    let (_, rest) = record.split_once(&start).expect("the answers are recorded");
    rest[..64].to_owned()
}

/// Gives a fresh project `demo` other answers, together with their record. An
/// earlier version of the command leaves such a project when a new version
/// writes the same answers otherwise.
pub fn record_other_answers(root: &Path) {
    static OTHER: OnceLock<(String, String)> = OnceLock::new();
    let (answers, hash) = OTHER.get_or_init(|| {
        let space = space();
        let answers = "schema = 1\n[project]\nname = \"Order Desk\"\nslug = \"demo\"\n\
                       license = \"apache-2.0\"\n";
        write(space.path(), "other.toml", answers);
        done(space.path(), &["new", "demo", "--answers", "other.toml"]);
        let root = space.path().join("demo");
        (read(&root, ANSWERS), recorded_hash(&root))
    });
    edit(root, RECORD, &recorded_hash(root), hash);
    write(root, ANSWERS, answers);
}

/// A project that was made from other answers, so that a run updates most of
/// its files, creates some, and has to keep one the user edited.
pub fn outdated() -> TempDir {
    let space = project();
    let root = space.path().join("demo");
    record_other_answers(&root);
    fs::remove_dir_all(root.join(".agents/skills")).expect("removed");
    edit(&root, "AGENTS.md", "# AGENTS.md", "# My own words");
    space
}

pub fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

pub fn write(root: &Path, path: &str, text: &str) {
    fs::write(root.join(path), text).unwrap_or_else(|error| panic!("{path}: {error}"));
}

/// Changes a file of a project.
pub fn edit(root: &Path, path: &str, from: &str, to: &str) {
    let text = read(root, path);
    assert!(text.contains(from), "{path} has no `{from}`");
    write(root, path, &text.replace(from, to));
}

/// Everything below a directory: names, kinds, permissions and contents.
pub fn picture(root: &Path) -> BTreeMap<String, (String, Vec<u8>)> {
    let mut picture = BTreeMap::new();
    let mut open = vec![root.to_path_buf()];
    while let Some(directory) = open.pop() {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue; // There is nothing yet.
        };
        for entry in entries {
            let path = entry.expect("readable").path();
            let about = fs::symlink_metadata(&path).expect("exists");
            let name = path.strip_prefix(root).expect("below");
            // With `/` on every platform, as the project's records write it.
            let names: Vec<_> = name.iter().map(|part| part.to_string_lossy()).collect();
            let bytes = if about.is_file() {
                fs::read(&path).expect("readable")
            } else {
                Vec::new()
            };
            let kind = format!("{:?} {}", about.file_type(), permissions(&about));
            picture.insert(names.join("/"), (kind, bytes));
            if about.is_dir() {
                open.push(path);
            }
        }
    }
    picture
}

/// The permissions of what `about` describes, as a picture holds them.
///
/// Windows marks a directory once a file is linked or renamed into it, for
/// backup programs. That is no permission and nothing the tool sets or could
/// keep, so only this mark of a directory is left out.
fn permissions(about: &fs::Metadata) -> String {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        const ARCHIVE: u32 = 0x20;
        let mark = if about.is_dir() { ARCHIVE } else { 0 };
        format!("attributes {:#x}", about.file_attributes() & !mark)
    }
    #[cfg(not(windows))]
    format!("{:?}", about.permissions())
}

/// Fails with the names that differ, not with the contents of every file.
#[track_caller]
pub fn assert_same(
    now: &BTreeMap<String, (String, Vec<u8>)>,
    expected: &BTreeMap<String, (String, Vec<u8>)>,
) {
    let names = now.keys().chain(expected.keys());
    let differing: Vec<&String> = names.filter(|n| now.get(*n) != expected.get(*n)).collect();
    assert!(differing.is_empty(), "these differ: {differing:?}");
}
