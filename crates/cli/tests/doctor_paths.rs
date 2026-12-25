//! The paths `scaffold doctor` writes: one kind of separator each, and what
//! lies in the project named from its directory with `/`.

mod support;

use std::fs;

use support::{project, scaffold, write};

const RECORD: &str = "demo/.scaffold/files.toml";

/// Scenario: project-check: Damaged record
#[test]
fn a_damaged_record_is_named_from_the_project_directory() {
    for file in [".scaffold/files.toml", ".scaffold/answers.toml"] {
        let space = project();
        let path = space.path().join("demo").join(file);
        fs::remove_file(&path).expect("removed");
        fs::create_dir(&path).expect("in its place");
        let ran = scaffold(space.path(), &["doctor", "demo"]);
        assert_eq!(ran.code, Some(1), "{ran:?}");
        let said = format!("cannot be read: {file}, where scaffold records");
        assert!(ran.stderr.contains(&said), "{ran:?}");
    }
}

/// Scenario: project-check: Damaged record
#[test]
fn a_record_that_cannot_be_parsed_is_named_from_the_project_directory() {
    let space = project();
    write(space.path(), RECORD, "<<<<<<< ours\n");
    let ran = scaffold(space.path(), &["doctor", "demo"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    let said = "cannot be read: .scaffold/files.toml, where scaffold records";
    assert!(ran.stderr.contains(said), "{ran:?}");
}

/// Scenario: project-check: Path quoted from a damaged record
#[test]
fn a_path_quoted_from_a_damaged_record_keeps_its_separators() {
    let space = project();
    let hash = "0".repeat(64);
    // TOML reads `\\` as one backslash: the path holds `a\b/c`.
    let record = format!(
        "schema = 1\n[[file]]\npath = \"a\\\\b/c\"\nsha256 = \"{hash}\"\nmodule = \"base\"\n"
    );
    write(space.path(), RECORD, &record);
    let ran = scaffold(space.path(), &["doctor", "demo"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    // The quote writes a backslash twice, and leaves it a backslash.
    assert!(ran.stderr.contains(r"`a\\b/c`"), "{ran:?}");
}

/// Scenario: project-check: Refused argument
#[test]
fn a_refused_argument_is_quoted_as_typed() {
    let space = project();
    let ran = scaffold(space.path(), &["doctor", "demo", r"extra/a\b"]);
    assert_eq!(ran.code, Some(2), "{ran:?}");
    assert!(ran.stderr.contains(r"'extra/a\b'"), "{ran:?}");
}

/// Scenario: project-check: Error that names a file of the project
#[test]
fn a_staging_directory_that_is_not_ours_is_named_from_the_project_directory() {
    let space = project();
    let staging = space.path().join("demo/.scaffold-staging");
    fs::create_dir(&staging).expect("created");
    write(&staging, "journal.toml", "schema = 1\n");
    write(&staging, "new", "a file where a directory belongs\n");
    let ran = scaffold(space.path(), &["doctor", "demo"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    let said = "error: .scaffold-staging is where scaffold prepares files";
    assert!(ran.stderr.starts_with(said), "{ran:?}");
}

/// Scenario: project-check: Error that names a file of the project
#[test]
fn a_run_that_is_writing_is_named_from_the_project_directory() {
    let space = project();
    let staging = space.path().join("demo/.scaffold-staging");
    fs::create_dir(&staging).expect("created");
    write(&staging, "journal.toml", "schema = 1\n");
    let lock = fs::File::create(staging.join("lock")).expect("created");
    lock.lock().expect("locked");
    let ran = scaffold(space.path(), &["doctor", "demo"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.stderr
            .ends_with("writing here; it uses .scaffold-staging\n"),
        "{ran:?}"
    );
}

/// Scenario: project-check: Command for a directory with a space
#[test]
fn the_command_to_restore_a_directory_with_a_space_works_as_written() {
    let space = support::space();
    support::done(space.path(), &["new", "my demo", "--default"]);
    let staging = space.path().join("my demo/.scaffold-staging");
    fs::create_dir(&staging).expect("created");
    write(&staging, "journal.toml", "schema = 1\n");
    let ran = scaffold(space.path(), &["doctor", "my demo"]);
    assert_eq!(
        ran.stdout,
        "An earlier run was killed while it changed my demo. \
         Run `scaffold new \"my demo\"` to restore the files.\n"
    );
    support::done(space.path(), &["new", "my demo", "--default"]);
    let ran = scaffold(space.path(), &["doctor", "my demo"]);
    assert_eq!(ran.stdout, "my demo is in order.\n");
}

/// Scenario: project-check: Paths written one way
#[cfg(unix)] // Windows: needs symbolic links, which a user may not create there by default.
#[test]
fn a_link_inside_a_skill_is_named_from_the_project_directory() {
    let space = project();
    let references = space
        .path()
        .join("demo/.agents/skills/agent-files/references");
    fs::create_dir(&references).expect("created");
    std::os::unix::fs::symlink("../SKILL.md", references.join("linked")).expect("linked");
    let ran = scaffold(space.path(), &["doctor", "demo"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    let said = "\n  .agents/skills/agent-files/references/linked: is a symbolic link; \
                skills hold plain files only\n";
    assert!(ran.stdout.contains(said), "{ran:?}");
}

/// What Windows makes of the ways to write a directory.
#[cfg(windows)]
mod windows {
    use std::os::windows::fs::OpenOptionsExt as _;
    use std::path::Path;

    use super::*;
    use crate::support::{Ran, edit};

    /// A project in `sub/demo`.
    fn nested() -> tempfile::TempDir {
        let space = support::space();
        fs::create_dir(space.path().join("sub")).expect("created");
        support::done(&space.path().join("sub"), &["new", "demo", "--default"]);
        space
    }

    fn doctor(from: &Path, directory: &str) -> Ran {
        scaffold(from, &["doctor", directory])
    }

    /// Scenario: project-check: Directory typed with both separators
    #[test]
    fn a_relative_directory_is_written_with_one_separator() {
        let space = nested();
        for (typed, shown) in [
            (r"sub/.\demo", "sub/demo"),
            (r"sub\demo", "sub/demo"),
            (r"sub\demo\", "sub/demo"),
            ("sub/demo/", "sub/demo"),
            (r".\sub/demo", "./sub/demo"),
            (r"sub\demo\..\demo", "sub/demo/../demo"),
        ] {
            let ran = doctor(space.path(), typed);
            assert_eq!(ran.stdout, format!("{shown} is in order.\n"), "{typed}");
        }
        let ran = doctor(&space.path().join("sub/demo"), r".\");
        assert_eq!(ran.stdout, ". is in order.\n");
        let ran = scaffold(&space.path().join("sub/demo"), &["doctor"]);
        assert_eq!(ran.stdout, ". is in order.\n");
    }

    /// Scenario: project-check: Directory typed with both separators
    #[test]
    fn a_directory_that_is_no_project_is_written_with_one_separator() {
        let space = nested();
        fs::create_dir(space.path().join("sub/empty")).expect("created");
        write(space.path(), "sub/notes.txt", "mine\n");
        for (typed, shown) in [
            (r"sub/.\missing", "sub/missing"),
            (r"sub/.\empty", "sub/empty"),
            (r"sub/.\", "sub"),
        ] {
            let ran = doctor(space.path(), typed);
            let said = format!("error: {shown} was not generated by scaffold\n");
            assert_eq!(ran.stderr, said, "{typed}");
        }
    }

    /// Scenario: project-check: Directory typed with both separators
    #[test]
    fn the_command_to_restore_a_project_is_written_with_one_separator_and_works() {
        let space = nested();
        let staging = space.path().join("sub/demo/.scaffold-staging");
        fs::create_dir(&staging).expect("created");
        write(&staging, "journal.toml", "schema = 1\n");
        let ran = doctor(space.path(), r"sub/.\demo");
        assert_eq!(
            ran.stdout,
            "An earlier run was killed while it changed sub/demo. \
             Run `scaffold new sub/demo` to restore the files.\n"
        );
        support::done(space.path(), &["new", "sub/demo", "--default"]);
        let ran = doctor(space.path(), "sub/demo");
        assert_eq!(ran.stdout, "sub/demo is in order.\n");
    }

    /// Scenario: project-check: Directory given in full
    #[test]
    fn a_full_directory_is_written_with_backslashes() {
        let space = nested();
        let full = space.path().join("sub").join("demo");
        let plain = full.to_str().expect("UTF-8");
        let forward = plain.replace('\\', "/");
        let mixed = format!(r"{}/sub\demo", space.path().display());
        let verbatim = format!(r"\\?\{plain}");
        // From the drive on, without naming the drive.
        let rooted = &forward[2..];
        for (typed, shown) in [
            (plain, plain),
            (&forward, plain),
            (&mixed, plain),
            (&verbatim, &verbatim),
            (rooted, &plain[2..]),
        ] {
            let ran = doctor(space.path(), typed);
            assert_eq!(ran.stdout, format!("{shown} is in order.\n"), "{typed}");
        }
    }

    /// Scenario: project-check: Directory given in full
    #[test]
    fn a_directory_that_is_a_file_is_named_with_backslashes() {
        let space = nested();
        let ran = doctor(space.path(), "sub/demo/README.md");
        assert!(ran.stderr.ends_with("is not a directory\n"), "{ran:?}");
        assert!(!ran.stderr.contains('/'), "{ran:?}");
    }

    /// Scenario: project-check: Refused name
    #[test]
    fn a_refused_name_is_written_with_one_separator() {
        let space = support::space();
        let ran = doctor(space.path(), "a:./demo");
        assert_eq!(ran.code, Some(1), "{ran:?}");
        assert!(ran.stderr.contains(r"`a:.\demo`"), "{ran:?}");
    }

    /// Opens a file so that nobody else can read it.
    fn hold(path: &Path) -> fs::File {
        fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .expect("held")
    }

    /// Scenario: project-check: Error that names a file of the project
    #[test]
    fn a_file_that_cannot_be_read_is_named_from_the_project_directory() {
        let skill = "demo/.agents/skills/mine";
        for (file, said) in [
            ("demo/README.md", "error: cannot read README.md: "),
            (
                "demo/.claude/skills/agent-files/SKILL.md",
                "error: cannot read .claude/skills/agent-files/SKILL.md: ",
            ),
            // Added by the user, so only the check of the agent files reads it.
            (
                "demo/.agents/skills/mine/SKILL.md",
                "error: .agents/skills/mine/SKILL.md: ",
            ),
        ] {
            let space = project();
            fs::create_dir(space.path().join(skill)).expect("created");
            write(
                space.path(),
                "demo/.agents/skills/mine/SKILL.md",
                "---\nname: mine\ndescription: Mine\n---\n",
            );
            let _held = hold(&space.path().join(file));
            let ran = doctor(space.path(), "demo");
            assert_eq!(ran.code, Some(1), "{ran:?}");
            assert!(ran.stderr.starts_with(said), "{ran:?}");
        }
    }

    /// Scenario: project-check: Error that names a file of the project
    #[test]
    fn a_finding_about_the_agent_files_names_the_file_with_slashes() {
        let space = project();
        let skill = ".claude/skills/agent-files/SKILL.md";
        edit(
            &space.path().join("demo"),
            skill,
            "name: agent-files",
            "name: x",
        );
        let ran = doctor(space.path(), r".\demo");
        assert!(
            ran.stdout.contains(&format!("  {skill} differs")),
            "{ran:?}"
        );
        assert!(!ran.stdout.contains('\\'), "{ran:?}");
    }
}
