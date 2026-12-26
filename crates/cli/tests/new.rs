//! `scaffold new` without a terminal.

mod support;

use std::fs;

#[cfg(target_os = "linux")] // Used by the test of a full disk, which says why.
use support::SCAFFOLD;
use support::{assert_same, done, edit, picture, project, read, scaffold, space, write};

/// Scenario: question-flow: Default run asks nothing
#[test]
fn the_default_run_shows_every_answer_and_creates_the_project() {
    let space = space();
    let ran = done(space.path(), &["new", "demo", "--default"]);
    for part in [
        "Name: demo",
        "Short name: demo",
        "License: MIT License",
        "Platforms: Back end",
        "The demo authors",
    ] {
        assert!(ran.stdout.contains(part), "no `{part}` in {}", ran.stdout);
    }
    assert!(!ran.stdout.contains("no tested"), "{}", ran.stdout);
    assert_eq!(ran.stderr, "");
    assert!(space.path().join("demo/README.md").is_file());
    assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 1);
}

#[test]
fn the_same_answers_give_the_same_bytes() {
    assert_same(&picture(project().path()), &picture(project().path()));
}

/// Scenario: question-flow: No terminal and no answers
#[test]
fn without_a_terminal_and_answers_it_ends_at_once() {
    let space = space();
    let ran = scaffold(space.path(), &["new", "demo"]);
    assert_eq!(ran.code, Some(2));
    assert!(ran.stderr.contains("--default"), "{}", ran.stderr);
    assert!(ran.stderr.contains("--answers"), "{}", ran.stderr);
    assert_same(&picture(space.path()), &picture(support::space().path()));
}

/// Scenario: answers-file: Vietnamese project name
#[test]
fn a_vietnamese_name_is_kept_and_its_short_name_is_plain() {
    let space = space();
    write(
        space.path(),
        "scaffold.toml",
        "schema = 1\n[project]\nname = \"Đơn hàng Việt\"\ncopyright_holder = \"Trần Ánh\"\n",
    );
    done(space.path(), &["new", "--answers", "scaffold.toml"]);
    let root = space.path().join("don-hang-viet");
    assert!(read(&root, "README.md").starts_with("# Đơn hàng Việt\n"));
    assert!(read(&root, "LICENSE").contains(" Trần Ánh\n"));
    assert!(read(&root, "tools/package.json").contains("\"don-hang-viet-tools\""));
}

#[test]
fn a_directory_with_spaces_and_vietnamese_letters_names_the_project() {
    let space = space();
    done(space.path(), &["new", "Đơn hàng Việt", "--default"]);
    let root = space.path().join("Đơn hàng Việt");
    assert!(read(&root, "README.md").starts_with("# Đơn hàng Việt\n"));
    done(space.path(), &["doctor", "Đơn hàng Việt"]);
}

/// Scenario: answers-file: Name reserved on Windows
#[test]
fn a_name_windows_reserves_is_refused_with_the_reason() {
    for name in ["Nul", "con", "Com1"] {
        let space = space();
        write(
            space.path(),
            "scaffold.toml",
            &format!("schema = 1\n[project]\nname = \"{name}\"\n"),
        );
        let ran = scaffold(space.path(), &["new", "--answers", "scaffold.toml"]);
        assert_eq!(ran.code, Some(1));
        assert!(ran.stderr.contains("Windows reserves this name"), "{ran:?}");
        assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 1);
    }
}

/// Scenario: answers-file: Regenerate from stored answers
#[test]
fn the_stored_answers_give_the_project_again() {
    let first = project();
    let stored = first.path().join("demo/.scaffold/answers.toml");
    let again = space();
    let stored = stored.to_str().expect("text");
    done(again.path(), &["new", "demo", "--answers", stored]);
    assert_same(&picture(again.path()), &picture(first.path()));
}

/// Scenario: answers-file: Year from answers
#[test]
fn the_year_comes_from_the_answers_and_not_from_the_clock() {
    let space = space();
    let answers =
        "schema = 1\n[project]\nname = \"Old\"\nyear = 1999\ncopyright_holder = \"Acme\"\n";
    write(space.path(), "scaffold.toml", answers);
    done(space.path(), &["new", "--answers", "scaffold.toml"]);
    let root = space.path().join("old");
    assert!(read(&root, "LICENSE").contains("Copyright (c) 1999 Acme"));
    // Later runs take it from the project.
    fs::remove_file(root.join("LICENSE")).expect("removed");
    done(space.path(), &["new", "old", "--default"]);
    assert!(read(&root, "LICENSE").contains("Copyright (c) 1999 Acme"));
}

/// Scenario: answers-file: Other answers for an existing project
#[test]
fn other_answers_for_an_existing_project_are_named_and_refused() {
    let space = project();
    write(
        space.path(),
        "scaffold.toml",
        "schema = 1\n[project]\nname = \"demo\"\nlicense = \"apache-2.0\"\nyear = 1999\n",
    );
    let before = picture(space.path());
    let ran = scaffold(space.path(), &["new", "demo", "--answers", "scaffold.toml"]);
    assert_eq!(ran.code, Some(1));
    assert!(
        ran.stderr.contains("project.year, project.license"),
        "{ran:?}"
    );
    assert_same(&picture(space.path()), &before);
}

#[test]
fn a_wrong_answer_ends_the_run_before_anything_is_written() {
    for (answers, expected) in [
        (
            "schema = 1\n[project]\nlicense = \"gpl\"\n",
            "choose from: mit, apache-2.0, proprietary",
        ),
        (
            "schema = 1\nplatforms = [\"mobile\"]\n",
            "`platforms`: `mobile`. Its app has not yet passed",
        ),
        (
            "schema = 1\nplatform = [\"web\"]\n",
            "did you mean `platforms`?",
        ),
        (
            "schema = 1\n[project]\nname = \"a\\nb\"\n",
            "`project.name`",
        ),
        (
            "schema = 2\n",
            "`schema` is 2, and this version of scaffold reads 1",
        ),
        ("schema = \n", "it is not valid TOML"),
    ] {
        let space = space();
        write(space.path(), "scaffold.toml", answers);
        let before = picture(space.path());
        let ran = scaffold(space.path(), &["new", "demo", "--answers", "scaffold.toml"]);
        assert_eq!(ran.code, Some(1));
        assert!(ran.stderr.contains(expected), "{}", ran.stderr);
        assert_same(&picture(space.path()), &before);
    }
}

#[test]
fn a_directory_with_files_is_refused_and_unchanged() {
    let space = space();
    fs::create_dir(space.path().join("demo")).expect("created");
    write(space.path(), "demo/notes.txt", "mine");
    let before = picture(space.path());
    let ran = scaffold(space.path(), &["new", "demo", "--default"]);
    assert_eq!(ran.code, Some(1));
    assert!(ran.stderr.contains("demo is not empty"), "{}", ran.stderr);
    assert_same(&picture(space.path()), &before);
}

#[test]
fn a_dry_run_lists_every_file_and_writes_none() {
    let space = space();
    let ran = done(space.path(), &["new", "demo", "--default", "--dry-run"]);
    assert!(
        ran.stdout.contains("  .principles/security.md\n"),
        "{}",
        ran.stdout
    );
    assert!(ran.stdout.contains("Nothing was written."));
    assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 0);
}

#[test]
fn an_edited_file_is_kept_and_the_new_version_lies_next_to_it() {
    let space = project();
    let root = space.path().join("demo");
    edit(&root, "README.md", "# demo", "# My own words");
    let mine = read(&root, "README.md");
    let ran = scaffold(space.path(), &["new", "demo", "--default"]);
    assert_eq!(ran.code, Some(3), "{ran:?}");
    assert!(ran.stdout.contains("conflict"), "{}", ran.stdout);
    assert!(
        ran.stdout.contains("README.md.scaffold-new"),
        "{}",
        ran.stdout
    );
    assert_eq!(read(&root, "README.md"), mine);
    assert!(read(&root, "README.md.scaffold-new").starts_with("# demo\n"));
}

#[test]
fn a_project_is_filled_up_again_and_then_left_alone() {
    let space = project();
    let complete = picture(space.path());
    let root = space.path().join("demo");
    let principles = root.join(".principles");
    let lost = fs::read_dir(&principles).expect("a directory").count();
    fs::remove_dir_all(principles).expect("removed");
    let ran = done(space.path(), &["new", "demo", "--default"]);
    let created = format!("create ({lost})");
    assert!(ran.stdout.contains(&created), "{}", ran.stdout);
    assert_same(&picture(space.path()), &complete);
    let ran = done(space.path(), &["new", "demo", "--default"]);
    assert!(
        ran.stdout.contains("already is up to date"),
        "{}",
        ran.stdout
    );
    assert_same(&picture(space.path()), &complete);
}

#[test]
fn the_current_directory_can_become_the_project() {
    let space = space();
    let here = space.path().join("demo");
    fs::create_dir(&here).expect("created");
    done(&here, &["new", ".", "--default"]);
    assert_same(&picture(&here), &picture(&project().path().join("demo")));
}

#[test]
fn a_repository_around_the_project_is_named() {
    let space = space();
    fs::create_dir(space.path().join(".git")).expect("created");
    let ran = done(space.path(), &["new", "demo", "--default"]);
    assert!(
        ran.stdout.contains("inside another Git repository"),
        "{}",
        ran.stdout
    );
}

/// Scenario: generation-safety: Failure during generation
#[test]
fn templates_that_do_not_fit_together_write_nothing() {
    use std::process::ExitCode;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut sources = scaffold_sources::read(&root).expect("readable");
    let fragment = "modules/ecosystem/ts/contrib/README.md";
    let file = sources.iter_mut().find(|file| file.path == fragment);
    // A second first heading, which only the merger notices.
    file.expect("a fragment").bytes = b"# Another title\n\nText.\n".to_vec();
    let space = space();
    let target = space.path().join("demo");
    let arguments = [
        "scaffold".into(),
        "new".into(),
        target.into(),
        "--default".into(),
    ];
    let code = scaffold_cli::run(arguments, &sources);
    assert_eq!(format!("{code:?}"), format!("{:?}", ExitCode::from(1)));
    assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 0);
}

/// Scenario: generation-safety: Disk full
#[cfg(target_os = "linux")] // Windows: has no `tmpfs` or `ulimit` to fill a disk with.
#[test]
fn a_full_disk_leaves_the_target_as_it_was() {
    // A small file system in memory, that only this test sees.
    let on_small_disk = |script: &str| {
        let space = space();
        let ran: support::Ran = std::process::Command::new("unshare")
            .args(["--user", "--map-root-user", "--mount", "sh", "-euc"])
            .arg(format!(
                "mount -t tmpfs -o size=2m small . && cd \"$PWD\" && {script}"
            ))
            .args(["sh", SCAFFOLD])
            .current_dir(space.path())
            .output()
            .expect("util-linux is installed")
            .into();
        ran
    };
    if on_small_disk("true").code != Some(0) {
        // Some systems do not let users do this. The limit on the size of
        // files below fails in the same place.
        let space = space();
        let ran: support::Ran = std::process::Command::new("sh")
            .args([
                "-c",
                "trap '' XFSZ; ulimit -f 1; \"$0\" new demo --default",
                SCAFFOLD,
            ])
            .current_dir(space.path())
            .output()
            .expect("a shell")
            .into();
        assert_eq!(ran.code, Some(1), "{ran:?}");
        assert!(ran.stderr.contains("cannot write"), "{ran:?}");
        assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 0);
        return;
    }
    let fill = "head -c 1900k /dev/zero > filler";
    let ran = on_small_disk(&format!(
        "{fill}; code=0; \"$1\" new demo --default || code=$?; ls -A; exit $code"
    ));
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(ran.stderr.contains("No space left on device"), "{ran:?}");
    assert!(ran.stderr.contains("cannot write"), "{ran:?}");
    assert!(ran.stdout.ends_with("\nfiller\n"), "{ran:?}");

    // The same while a project is changed.
    let ran = on_small_disk(
        "\"$1\" new demo --default > /dev/null; \
         cd demo/.scaffold; old=$(sha256sum < answers.toml); \
         sed -i 's/name = \"demo\"/name = \"other\"/' answers.toml; \
         new=$(sha256sum < answers.toml); \
         sed -i \"s/${old%% *}/${new%% *}/\" files.toml; cd ../..; \
         rm -r demo/.agents demo/.claude; \
         find demo -type f | sort | xargs sha256sum > before; \
         head -c 4M /dev/zero > filler || true; \
         code=0; \"$1\" new demo --default || code=$?; \
         rm filler; find demo -type f | sort | xargs sha256sum > after; \
         cmp before after && ls -A demo | grep -c staging || true; exit $code",
    );
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(ran.stderr.contains("No space left on device"), "{ran:?}");
    assert!(ran.stdout.ends_with("\n0\n"), "{ran:?}");
}

/// Scenario: generation-safety: Killed run that had moved the answers
#[test]
fn a_killed_run_is_undone_before_the_answers_are_read() {
    let space = project();
    let root = space.path().join("demo");
    let before = picture(space.path());
    // As a run leaves it that is killed after it moved the answers away.
    let staging = root.join(".scaffold-staging");
    fs::create_dir_all(staging.join("old")).expect("created");
    fs::rename(root.join(".scaffold/answers.toml"), staging.join("old/0")).expect("moved");
    let zeros = "0".repeat(64);
    let journal = format!(
        "schema = 1\n[[step]]\npath = \".scaffold/answers.toml\"\nhad = \"{zeros}\"\nwrote = \"{zeros}\"\n"
    );
    write(&staging, "journal.toml", &journal);
    let answers = "demo/.scaffold/answers.toml";
    let ran = done(space.path(), &["new", "demo", "--answers", answers]);
    assert!(ran.stderr.contains("Its changes were undone"), "{ran:?}");
    assert_same(&picture(space.path()), &before);
}

/// Scenario: generation-safety: Name the system cannot store
#[test]
fn a_name_the_system_cannot_store_is_refused_with_its_reason() {
    for (argument, name) in [
        ("con", "con"),
        ("a:b", "a:b"),
        ("nul/demo", "nul"),
        ("ends.", "ends."),
        ("ends ", "ends "),
    ] {
        let space = space();
        let ran = scaffold(space.path(), &["new", argument, "--default"]);
        assert_eq!(ran.code, Some(1), "{argument}: {ran:?}");
        let said = format!("cannot be named `{name}`");
        assert!(ran.stderr.contains(&said), "{argument}: {ran:?}");
        assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 0);
    }
}

#[test]
fn control_characters_do_not_reach_the_terminal() {
    let space = space();
    write(
        space.path(),
        "scaffold.toml",
        "schema = 1\n\"\\u001b[2Jhidden\" = \"x\"\n",
    );
    let ran = scaffold(space.path(), &["new", "demo", "--answers", "scaffold.toml"]);
    assert_eq!(ran.code, Some(1));
    assert!(!ran.stderr.contains('\u{1b}'), "{ran:?}");
    assert!(ran.stderr.contains("hidden"), "{ran:?}");
}
