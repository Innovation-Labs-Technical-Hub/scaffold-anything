//! Small projects to write, and exact pictures of directories.

#![allow(dead_code)] // Each test file uses a part of it.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use scaffold_plan::{Change, Plan, PlanError, Target};
use scaffold_tree::{File, Tree, TreePath};
use tempfile::TempDir;

pub const ANSWERS: &str = ".scaffold/answers.toml";

/// An empty directory below the build directory.
pub fn space() -> TempDir {
    tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a temporary directory")
}

pub fn tree(files: &[(&str, &str)]) -> Tree {
    let mut tree = Tree::default();
    for (path, text) in files.iter().chain(&[(ANSWERS, "schema = 1\n")]) {
        let file = File {
            bytes: text.as_bytes().to_vec(),
            executable: *path == "run.sh",
            owner: "base".to_owned(),
        };
        tree.insert(TreePath::new(path).expect("valid"), file)
            .expect("free");
    }
    tree
}

/// The first version of a project.
pub fn first() -> Tree {
    tree(&[
        ("README.md", "one\n"),
        ("docs/guide.md", "guide one\n"),
        ("docs/old/gone.md", "gone\n"),
        ("run.sh", "#!/bin/sh\n"),
        ("same.md", "same\n"),
    ])
}

/// The second version: files changed, added and removed.
pub fn second() -> Tree {
    tree(&[
        ("README.md", "two\n"),
        ("docs/guide.md", "guide two\n"),
        ("new/deep/file.md", "new\n"),
        ("run.sh", "#!/bin/sh\necho two\n"),
        ("same.md", "same\n"),
    ])
}

pub fn plan(path: &Path, tree: &Tree) -> Result<Plan, PlanError> {
    Plan::new(&Target::inspect(path)?, tree)
}

pub fn write(path: &Path, tree: &Tree) -> Result<(), PlanError> {
    plan(path, tree)?.apply(&|| true)
}

/// A directory with the first version of the project.
pub fn project() -> TempDir {
    let space = space();
    write(&space.path().join("demo"), &first()).expect("a new project");
    space
}

pub fn changes(plan: &Plan, change: Change) -> Vec<String> {
    plan.entries()
        .iter()
        .filter(|entry| entry.change == change)
        .map(|entry| entry.path.to_string())
        .collect()
}

/// Everything below a directory: names, kinds, contents and permissions.
pub fn picture(root: &Path) -> BTreeMap<String, String> {
    fn add(root: &Path, directory: &Path, picture: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(directory).expect("readable") {
            let path = entry.expect("readable").path();
            let about = fs::symlink_metadata(&path).expect("exists");
            let name = path.strip_prefix(root).expect("below").to_string_lossy();
            let content = if about.is_symlink() {
                format!("-> {}", fs::read_link(&path).expect("a link").display())
            } else if about.is_dir() {
                add(root, &path, picture);
                "directory".to_owned()
            } else {
                String::from_utf8_lossy(&fs::read(&path).expect("readable")).into_owned()
            };
            let content = format!("{} {content}", permissions(&about));
            picture.insert(name.into_owned(), content);
        }
    }
    let mut picture = BTreeMap::new();
    if root.is_dir() {
        add(root, root, &mut picture);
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

/// Asserts that writing is refused with this text and changes nothing.
pub fn refused(space: &Path, target: &Path, tree: &Tree) -> String {
    let before = picture(space);
    let error = write(target, tree).expect_err("must be refused");
    assert_eq!(picture(space), before, "{error}");
    error.to_string()
}
