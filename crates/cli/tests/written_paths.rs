//! No path the command writes on Windows starts with `\\?\`.

#![cfg(windows)]

mod support;

use std::fs;
use std::io::Write as _;
use std::path::Path;

use support::{Ran, edit, project, scaffold, space, write};

const PREFIX: &str = r"\\?\";

/// Runs the command, and refuses the prefix in all it says.
fn said(directory: &Path, arguments: &[&str]) -> Ran {
    let ran = scaffold(directory, arguments);
    assert!(!ran.stdout.contains(PREFIX), "{arguments:?}: {ran:?}");
    assert!(!ran.stderr.contains(PREFIX), "{arguments:?}: {ran:?}");
    ran
}

/// The path as the system names it, without the prefix.
fn plain(path: &Path) -> String {
    let real = fs::canonicalize(path).expect("there").display().to_string();
    real.strip_prefix(PREFIX).expect("a full path").to_owned()
}

/// Scenario: generation-safety: Paths of a new project
#[test]
fn creating_and_updating_a_project_write_plain_paths() {
    let space = space();
    fs::create_dir(space.path().join(".git")).expect("created");
    let root = format!(r"{}\demo", plain(space.path()));
    let ran = said(space.path(), &["new", "demo", "--default", "--dry-run"]);
    assert!(
        ran.stdout.contains(&format!("Plan for {root}\n")),
        "{ran:?}"
    );
    let ran = said(space.path(), &["new", "demo", "--default"]);
    for part in [
        format!("  Directory: {root}\n"),
        format!("inside another Git repository, {}.", plain(space.path())),
        format!("Plan for {root}\n"),
        format!("Created demo in {root}.\n"),
    ] {
        assert!(ran.stdout.contains(&part), "no `{part}` in {ran:?}");
    }
    let ran = said(space.path(), &["new", "demo", "--default"]);
    let same = format!("{root} already is up to date.\n");
    assert!(ran.stdout.contains(&same), "{ran:?}");
    fs::remove_file(space.path().join("demo/LICENSE")).expect("removed");
    let ran = said(space.path(), &["new", "demo", "--default"]);
    let updated = format!("{root} is up to date with its answers.\n");
    assert!(ran.stdout.contains(&updated), "{ran:?}");
    edit(&space.path().join("demo"), "README.md", "# demo", "# Mine");
    let ran = said(space.path(), &["new", "demo", "--default", "--dry-run"]);
    assert!(
        ran.stdout.contains(&format!("Plan for {root}\n")),
        "{ran:?}"
    );
}

/// Scenario: generation-safety: Refusal that names a path
#[test]
fn refusals_write_plain_paths() {
    let space = project();
    let here = plain(space.path());
    write(space.path(), "other.toml", "schema = 1\nplatforms = []\n");
    let ran = said(space.path(), &["new", "demo", "--answers", "other.toml"]);
    let other = format!("error: {here}\\demo was generated from other answers");
    assert!(ran.stderr.starts_with(&other), "{ran:?}");

    fs::create_dir(space.path().join("full")).expect("created");
    write(space.path(), "full/notes.txt", "mine\n");
    let ran = said(space.path(), &["new", "full", "--default"]);
    let full = format!("error: {here}\\full is not empty");
    assert!(ran.stderr.starts_with(&full), "{ran:?}");

    let ran = said(space.path(), &["new", "other.toml", "--default"]);
    let file = format!("error: {here}\\other.toml exists and is not a directory");
    assert!(ran.stderr.starts_with(&file), "{ran:?}");

    write(space.path(), "demo/.scaffold/files.toml", "<<<<<<< ours\n");
    let ran = said(space.path(), &["new", "demo", "--default"]);
    let bad = format!("error: {here}\\demo\\.scaffold\\files.toml, where");
    assert!(ran.stderr.starts_with(&bad), "{ran:?}");
}

/// Scenario: generation-safety: Refusal that names a path
#[test]
fn a_path_typed_with_the_prefix_is_written_without_it() {
    let space = space();
    let here = plain(space.path());
    let missing = format!(r"{PREFIX}{here}\none.toml");
    let ran = said(space.path(), &["new", "demo", "--answers", &missing]);
    let cannot = format!("cannot read the answers in {here}\\none.toml: ");
    assert!(ran.stderr.contains(&cannot), "{ran:?}");

    write(space.path(), "bad.toml", "schema = \n");
    let bad = format!(r"{PREFIX}{here}\bad.toml");
    let ran = said(space.path(), &["new", "demo", "--answers", &bad]);
    let invalid = format!("error: {here}\\bad.toml: it is not valid TOML");
    assert!(ran.stderr.starts_with(&invalid), "{ran:?}");

    let typed = format!(r"{PREFIX}{here}\demo");
    let ran = said(space.path(), &["new", &typed, "--default"]);
    assert!(
        ran.stdout.contains(&format!("in {here}\\demo.\n")),
        "{ran:?}"
    );
    let ran = said(space.path(), &["doctor", &typed]);
    assert_eq!(ran.stdout, format!("{here}\\demo is in order.\n"));
}

/// Scenario: generation-safety: Paths of a new project
#[test]
fn an_interrupted_run_is_reported_and_undone_with_plain_paths() {
    let space = project();
    let root = format!(r"{}\demo", plain(space.path()));
    let staging = space.path().join("demo/.scaffold-staging");
    fs::create_dir(&staging).expect("created");
    // A file the killed run made new, and somebody has changed since.
    let hash = "0".repeat(64);
    let journal = format!("schema = 1\n[[step]]\npath = \"README.md\"\nwrote = \"{hash}\"\n");
    write(&staging, "journal.toml", &journal);
    let ran = said(space.path(), &["new", "demo", "--default", "--dry-run"]);
    let killed = format!("error: an earlier run was killed while it changed {root};");
    assert!(ran.stderr.starts_with(&killed), "{ran:?}");
    let ran = said(space.path(), &["new", "demo", "--default"]);
    let undone = format!("killed while it changed {root}. Its changes were undone.");
    assert!(ran.stderr.contains(&undone), "{ran:?}");
    let kept = format!("changed again since: {root}\\README.md.");
    assert!(ran.stderr.contains(&kept), "{ran:?}");
}

/// Scenario: generation-safety: Directory on a share
///
/// Through the share of this computer's own drive, which an administrator has.
#[test]
fn a_directory_on_a_share_is_written_as_a_share() {
    let space = space();
    let here = plain(space.path());
    let (drive, rest) = here.split_once(r":\").expect("a drive");
    let share = format!(r"\\localhost\{drive}$\{rest}");
    if fs::metadata(&share).is_err() {
        // Not through `eprintln!`, which a test run would hide.
        let _ = writeln!(std::io::stderr(), "skipped: {share} cannot be reached");
        return;
    }
    let target = format!(r"{share}\demo");
    let ran = said(space.path(), &["new", &target, "--default"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.stdout.contains(&format!("in {target}.\n")), "{ran:?}");
}

/// Scenario: generation-safety: Long path
#[test]
fn a_long_path_is_written_in_full_without_the_prefix() {
    let space = space();
    let mut deep = std::path::PathBuf::from("deep");
    while deep.as_os_str().len() < 300 {
        deep.push("a-directory-with-a-long-name");
    }
    fs::create_dir_all(space.path().join(&deep)).expect("created");
    let full = format!(r"{}\{}\demo", plain(space.path()), deep.display());
    assert!(full.len() > 260);
    let ran = said(space.path(), &["new", &full, "--default"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.stdout.contains(&format!("in {full}.\n")), "{ran:?}");
}
