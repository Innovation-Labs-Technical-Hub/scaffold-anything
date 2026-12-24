//! The directory files are prepared in, when it is not as a run left it.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use support::{first, picture, project, refused, second, space, write};

const SIGNATURE: &str = "scaffold prepares files here and removes this directory itself.\n";
#[cfg(unix)] // Used by the test of links, which says why.
const NAMES: &[&str] = &[
    "lock",
    "new",
    "old",
    "journal.toml",
    "journal.tmp",
    ".gitignore",
];

/// The places where files are prepared: beside a new project, and in one that
/// is changed. Each with the target and what is written there.
fn places(space: &Path) -> [(PathBuf, PathBuf); 2] {
    [
        (space.join(".other.scaffold-staging"), space.join("other")),
        (space.join("demo/.scaffold-staging"), space.join("demo")),
    ]
}

/// Scenario: generation-safety: Link where files are prepared
#[cfg(unix)] // Windows: needs symbolic links, which a user may not create there by default.
#[test]
fn a_link_where_files_are_prepared_is_refused_and_not_followed() {
    use std::os::unix::fs::symlink;
    for place in 0..2 {
        for name in NAMES {
            for is_signed in [false, true] {
                let space = project();
                let outside = space.path().join("outside");
                fs::create_dir(&outside).expect("created");
                fs::write(outside.join("0"), "precious").expect("written");
                let (staging, target) = &places(space.path())[place];
                fs::create_dir(staging).expect("created");
                if is_signed && *name != "lock" {
                    fs::write(staging.join("lock"), SIGNATURE).expect("written");
                }
                let is_directory = ["new", "old"].contains(name);
                let victim = if is_directory {
                    outside
                } else {
                    outside.join("0")
                };
                symlink(victim, staging.join(name)).expect("linked");
                let error = refused(space.path(), target, &second());
                assert!(error.contains(".scaffold-staging"), "{name}: {error}");
            }
        }
        // The place itself is a link.
        let space = project();
        fs::create_dir(space.path().join("outside")).expect("created");
        let (staging, target) = &places(space.path())[place];
        symlink(space.path().join("outside"), staging).expect("linked");
        let error = refused(space.path(), target, &second());
        assert!(error.contains(".scaffold-staging"), "{error}");
        // A link that leads nowhere would be created by following it.
        fs::remove_file(staging).expect("removed");
        fs::create_dir(staging).expect("created");
        symlink(space.path().join("nowhere"), staging.join("lock")).expect("linked");
        refused(space.path(), target, &second());
    }
}

/// Scenario: generation-safety: Directory of the user where files are prepared
#[test]
fn a_directory_that_only_looks_like_the_tools_is_kept() {
    for place in 0..2 {
        let space = project();
        let (staging, target) = &places(space.path())[place];
        fs::create_dir_all(staging.join("old")).expect("created");
        fs::write(staging.join("old/thesis.txt"), "years of work").expect("written");
        let error = refused(space.path(), target, &second());
        assert!(error.contains(".scaffold-staging"), "{error}");
        // Also with a file named `lock` that no text can be read from.
        fs::write(staging.join("lock"), [0xff, 0xfe]).expect("written");
        let error = refused(space.path(), target, &second());
        assert!(error.contains(".scaffold-staging"), "{error}");
        // Also with a file named like the journal.
        fs::write(staging.join("lock"), "my lock").expect("written");
        fs::write(staging.join("journal.toml"), "my journal").expect("written");
        fs::write(staging.join("journal.tmp"), "my draft").expect("written");
        let error = refused(space.path(), target, &second());
        assert!(error.contains(".scaffold-staging"), "{error}");
        assert!(error.contains("did not make"), "{error}");
    }
}

/// The tool never writes a journal beside a target, so one there is no way
/// back, whatever it says.
#[test]
fn a_journal_beside_a_target_is_somebody_elses() {
    let space = space();
    let staging = space.path().join(".demo.scaffold-staging");
    fs::create_dir(&staging).expect("created");
    fs::write(staging.join("journal.toml"), "schema = 1\n").expect("written");
    fs::write(staging.join("lock"), SIGNATURE).expect("written");
    let error = refused(space.path(), &space.path().join("demo"), &first());
    assert!(error.contains("did not make"), "{error}");
}

/// Scenario: generation-safety: Something else beside a killed run
#[test]
fn a_file_of_others_does_not_make_a_repository_full() {
    let space = space();
    let demo = space.path().join("demo");
    fs::create_dir_all(demo.join(".git")).expect("created");
    fs::create_dir(demo.join(".scaffold-staging")).expect("created");
    fs::write(demo.join(".scaffold-staging/lock"), SIGNATURE).expect("written");
    fs::write(demo.join(".scaffold-staging/.DS_Store"), "somebody's").expect("written");
    write(&demo, &first()).expect("written");
    assert!(demo.join("README.md").is_file());
    assert!(demo.join(".scaffold-staging/.DS_Store").is_file());
}

#[test]
fn files_of_others_next_to_the_prepared_ones_are_kept() {
    for place in 0..2 {
        let space = project();
        let (staging, target) = &places(space.path())[place];
        fs::create_dir(staging).expect("created");
        fs::write(staging.join(".DS_Store"), "somebody's").expect("written");
        fs::write(staging.join("lock"), SIGNATURE).expect("written");
        write(target, &second()).expect("written");
        let left: Vec<String> = picture(staging).into_keys().collect();
        assert_eq!(left, [".DS_Store", "lock"]);
    }
}

#[test]
fn what_a_run_left_that_was_killed_at_its_end_is_removed() {
    let space = project();
    let demo = space.path().join("demo");
    let before = picture(space.path());
    for staging in [
        demo.join(".scaffold-staging"),
        space.path().join(".demo.scaffold-staging"),
    ] {
        fs::create_dir_all(staging.join("old")).expect("created");
        fs::write(staging.join("old/0"), "replaced").expect("written");
        fs::write(staging.join("lock"), SIGNATURE).expect("written");
    }
    // There is nothing to write, and it is cleaned up all the same.
    write(&demo, &first()).expect("nothing to do");
    assert_eq!(picture(space.path()), before);
    // Killed between the last two steps, it leaves an empty directory.
    fs::create_dir(demo.join(".scaffold-staging")).expect("created");
    fs::create_dir(space.path().join(".demo.scaffold-staging")).expect("created");
    write(&demo, &first()).expect("nothing to do");
    assert_eq!(picture(space.path()), before);
}

#[test]
fn a_long_name_of_a_directory_is_no_obstacle() {
    let space = space();
    let name = "n".repeat(240);
    write(&space.path().join(&name), &first()).expect("created");
    let existing = "m".repeat(240);
    fs::create_dir(space.path().join(&existing)).expect("created");
    write(&space.path().join(&existing), &first()).expect("created");
    assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 2);
}

/// Scenario: generation-safety: Permissions kept
#[cfg(unix)] // Windows: has no Unix permission bits to set or read.
#[test]
fn an_updated_file_keeps_the_permissions_the_user_gave_it() {
    use std::os::unix::fs::PermissionsExt as _;
    let space = project();
    let demo = space.path().join("demo");
    let mode = |name: &str| {
        let about = fs::metadata(demo.join(name)).expect("exists");
        about.permissions().mode() & 0o777
    };
    for (name, mode) in [
        ("README.md", 0o600),
        ("docs/guide.md", 0o755),
        ("run.sh", 0o640),
    ] {
        let permissions = fs::Permissions::from_mode(mode);
        fs::set_permissions(demo.join(name), permissions).expect("set");
    }
    write(&demo, &second()).expect("updated");
    assert_eq!(fs::read(demo.join("README.md")).expect("read"), b"two\n");
    assert_eq!(mode("README.md"), 0o600);
    assert_eq!(mode("docs/guide.md"), 0o755);
    // A program stays one, for those who may read it.
    assert_eq!(mode("run.sh"), 0o750);
}

#[cfg(unix)] // Windows: has no Unix groups or permission bits.
#[test]
fn an_empty_directory_keeps_its_group_and_permissions() {
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _, chown};
    let space = space();
    let target = space.path().join("shared");
    fs::create_dir(&target).expect("created");
    let own = fs::metadata(&target).expect("exists").gid();
    // Any other group of the user will do; without one there is nothing to see.
    let output = std::process::Command::new("id").arg("-G").output();
    let groups = String::from_utf8(output.expect("runs").stdout).expect("numbers");
    let other = groups
        .split_whitespace()
        .filter_map(|group| group.parse::<u32>().ok())
        .find(|group| *group != own && chown(&target, None, Some(*group)).is_ok());
    fs::set_permissions(&target, fs::Permissions::from_mode(0o2775)).expect("set");
    write(&target, &first()).expect("filled");
    let about = fs::metadata(&target).expect("exists");
    assert_eq!(about.gid(), other.unwrap_or(own));
    assert_eq!(about.permissions().mode() & 0o7777, 0o2775);
}
