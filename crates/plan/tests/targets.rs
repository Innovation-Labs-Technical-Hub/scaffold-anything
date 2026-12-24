//! Which directories the tool writes into.

mod support;

use std::fs;

use scaffold_plan::{Change, State, Target};
use support::{changes, first, picture, plan, project, refused, second, space, write};

/// Scenario: generation-safety: Non-empty directory refused
#[test]
fn a_directory_with_a_file_is_refused_and_named() {
    let space = space();
    let target = space.path().join("full");
    fs::create_dir(&target).expect("created");
    fs::write(target.join("notes.txt"), "mine").expect("written");
    let error = refused(space.path(), &target, &first());
    assert!(error.contains("full"), "{error}");
    assert!(error.contains("notes.txt"), "{error}");
}

/// Scenario: generation-safety: New directory accepted
#[test]
fn a_directory_that_does_not_exist_is_created_with_its_parents() {
    let space = space();
    for name in ["demo", "deep/er/demo", "Đơn hàng Việt/my project"] {
        let target = space.path().join(name);
        write(&target, &first()).expect("created");
        assert_eq!(
            fs::read_to_string(target.join("README.md")).ok().as_deref(),
            Some("one\n")
        );
        let parent = target.parent().expect("has one");
        assert!(
            !fs::read_dir(parent)
                .expect("readable")
                .any(|e| { e.is_ok_and(|e| e.file_name().to_string_lossy().contains("staging")) })
        );
    }
}

#[test]
fn an_empty_directory_is_filled_and_keeps_its_permissions() {
    let space = space();
    let target = space.path().join("demo");
    fs::create_dir(&target).expect("created");
    #[cfg(unix)] // Windows: has no mode to close the directory with.
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&target, fs::Permissions::from_mode(0o700)).expect("set");
    }
    let before = fs::metadata(&target).expect("exists").permissions();
    write(&target, &first()).expect("filled");
    assert_eq!(fs::metadata(&target).expect("exists").permissions(), before);
    assert!(target.join("docs/guide.md").is_file());
}

/// Scenario: generation-safety: Fresh Git repository accepted
#[test]
fn a_fresh_repository_is_filled_and_git_is_untouched() {
    let space = space();
    let target = space.path().join("demo");
    fs::create_dir_all(target.join(".git/refs")).expect("created");
    fs::write(target.join(".git/HEAD"), "ref: refs/heads/main\n").expect("written");
    let before = picture(&target.join(".git"));
    write(&target, &first()).expect("filled");
    assert_eq!(picture(&target.join(".git")), before);
    assert!(target.join("README.md").is_file());
    assert!(!target.join(".scaffold-staging").exists());
}

/// Scenario: generation-safety: Target is not a directory
#[cfg(unix)] // Windows: needs symbolic links, which a user may not create there by default.
#[test]
fn a_file_or_a_link_that_leads_nowhere_is_refused_and_named() {
    let space = space();
    let file = space.path().join("file");
    fs::write(&file, "mine").expect("written");
    assert!(refused(space.path(), &file, &first()).contains("/file "));
    let link = space.path().join("link");
    std::os::unix::fs::symlink("nowhere", &link).expect("linked");
    assert!(refused(space.path(), &link, &first()).contains("/link "));
    let error = refused(space.path(), &file.join("demo"), &first());
    assert!(error.contains("/file"), "{error}");
}

#[cfg(unix)] // Windows: needs symbolic links, which a user may not create there by default.
#[test]
fn a_link_to_a_directory_is_followed_and_stays() {
    let space = space();
    fs::create_dir(space.path().join("real")).expect("created");
    let link = space.path().join("link");
    std::os::unix::fs::symlink("real", &link).expect("linked");
    write(&link, &first()).expect("filled");
    assert!(link.is_symlink());
    assert!(space.path().join("real/README.md").is_file());
}

/// Scenario: generation-safety: Unreadable state refused
#[test]
fn a_project_with_damaged_state_is_refused_and_the_file_is_named() {
    let hash = "a".repeat(64);
    let outside = format!(
        "schema = 1\n[[file]]\npath = \"../../outside\"\nsha256 = \"{hash}\"\nmodule = \"x\"\n"
    );
    for (file, content) in [
        (".scaffold/files.toml", None),
        (".scaffold/answers.toml", None),
        (".scaffold/files.toml", Some("<<<<<<< ours\n")),
        (".scaffold/files.toml", Some("schema = 9\n")),
        (".scaffold/files.toml", Some(outside.as_str())),
    ] {
        let space = project();
        let target = space.path().join("demo");
        match content {
            Some(content) => fs::write(target.join(file), content).expect("written"),
            None => fs::remove_file(target.join(file)).expect("removed"),
        }
        let error = refused(space.path(), &target, &second());
        // The error names the path as this platform writes it.
        assert!(error.replace('\\', "/").contains(file), "{error}");
    }
}

/// Scenario: generation-safety: Name the system cannot store
#[test]
fn a_directory_some_platform_cannot_store_is_not_created() {
    let space = space();
    // Windows reads `ends.` as `ends`, which may well be there.
    fs::create_dir(space.path().join("ends")).expect("created");
    for (path, name) in [
        ("con", "con"),
        ("a:b", "a:b"),
        ("nul/demo", "nul"),
        ("ends.", "ends."),
        ("ends ", "ends "),
    ] {
        let error = refused(space.path(), &space.path().join(path), &first());
        let said = format!("cannot be named `{name}`");
        assert!(error.contains(&said), "{path}: {error}");
    }
}

#[cfg(windows)] // Elsewhere a drive letter is part of a name like any other.
#[test]
fn a_drive_without_a_root_is_named_as_it_was_typed() {
    let space = space();
    for (path, typed) in [
        (r"C:demo", r"C:demo"),
        (r"C:.\demo", r"C:.\demo"),
        (r"C:./demo/deeper", r"C:./demo"),
    ] {
        let error = refused(space.path(), path.as_ref(), &first());
        let said = format!("cannot be named `{typed}`");
        assert!(error.contains(&said), "{path}: {error}");
    }
}

#[test]
fn an_existing_directory_is_written_into_whatever_it_is_called() {
    let space = space();
    let existing = space.path().join("com1.d");
    fs::create_dir(&existing).expect("created");
    write(&existing.join("demo"), &first()).expect("written");
    assert!(existing.join("demo/README.md").is_file());
}

/// Scenario: generation-safety: Target inside another repository
#[test]
fn a_repository_around_the_target_is_reported() {
    let space = space();
    fs::create_dir_all(space.path().join("outer/.git")).expect("created");
    let target = Target::inspect(&space.path().join("outer/apps/demo")).expect("accepted");
    assert!(matches!(target.state(), State::Missing));
    let outer = space.path().join("outer").canonicalize().expect("exists");
    assert_eq!(target.enclosing_repository(), Some(outer.as_path()));
    // Its own repository is not around it.
    let own = Target::inspect(&space.path().join("outer")).expect("accepted");
    assert_ne!(own.enclosing_repository(), Some(outer.as_path()));
}

#[test]
fn a_directory_named_like_the_staging_directory_is_not_touched() {
    let space = space();
    let foreign = space.path().join(".demo.scaffold-staging");
    fs::create_dir(&foreign).expect("created");
    fs::write(foreign.join("notes.txt"), "mine").expect("written");
    let error = refused(space.path(), &space.path().join("demo"), &first());
    assert!(error.contains(".demo.scaffold-staging"), "{error}");
}

/// Scenario: generation-safety: Dry run
#[test]
fn making_a_plan_changes_nothing() {
    let space = project();
    let target = space.path().join("demo");
    let before = picture(space.path());
    let plan = plan(&target, &second()).expect("a plan");
    assert_eq!(changes(&plan, Change::Create), ["new/deep/file.md"]);
    assert_eq!(picture(space.path()), before);
}
