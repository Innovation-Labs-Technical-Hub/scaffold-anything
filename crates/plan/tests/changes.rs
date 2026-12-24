//! What happens to the files of an existing project.

mod support;

use std::fs;

use scaffold_plan::{Change, PlanError};
#[cfg(unix)] // Used by the test of links, which says why.
use support::refused;
use support::{changes, first, picture, plan, project, second, tree, write};

/// Scenario: generation-safety: Unchanged file updated
#[test]
fn files_nobody_changed_become_the_new_version() {
    let space = project();
    let target = space.path().join("demo");
    let plan = plan(&target, &second()).expect("a plan");
    assert_eq!(
        changes(&plan, Change::Update),
        [
            "README.md",
            "docs/guide.md",
            "run.sh",
            ".scaffold/files.toml"
        ]
    );
    assert_eq!(changes(&plan, Change::Remove), ["docs/old/gone.md"]);
    assert_eq!(
        changes(&plan, Change::Unchanged),
        [".scaffold/answers.toml", "same.md"]
    );
    plan.apply(&|| true).expect("applied");

    // The result is what a new project would be.
    let fresh = support::space();
    write(&fresh.path().join("demo"), &second()).expect("a new project");
    assert_eq!(picture(space.path()), picture(fresh.path()));
}

#[test]
fn writing_the_same_version_again_does_nothing() {
    let space = project();
    let before = picture(space.path());
    let plan = plan(&space.path().join("demo"), &first()).expect("a plan");
    assert!(plan.is_empty());
    plan.apply(&|| true).expect("applied");
    assert_eq!(picture(space.path()), before);
}

/// Scenario: generation-safety: Changed file kept
#[test]
fn a_file_the_user_changed_is_kept_and_the_new_version_lies_next_to_it() {
    let space = project();
    let target = space.path().join("demo");
    fs::write(target.join("README.md"), "mine\n").expect("written");
    for _ in 0..2 {
        let plan = plan(&target, &second()).expect("a plan");
        assert_eq!(changes(&plan, Change::Conflict), ["README.md"]);
        plan.apply(&|| true).expect("applied");
        assert_eq!(fs::read(target.join("README.md")).expect("kept"), b"mine\n");
        assert_eq!(
            fs::read(target.join("README.md.scaffold-new")).expect("written"),
            b"two\n"
        );
        assert!(!target.join("README.md.scaffold-new.2").exists());
    }
    // Taking the new version ends the conflict.
    fs::rename(
        target.join("README.md.scaffold-new"),
        target.join("README.md"),
    )
    .expect("renamed");
    let plan = plan(&target, &second()).expect("a plan");
    assert_eq!(changes(&plan, Change::Conflict), [""; 0]);
}

/// Scenario: generation-safety: Earlier new version still there
#[test]
fn an_earlier_new_version_is_kept_and_the_next_gets_a_number() {
    let space = project();
    let target = space.path().join("demo");
    fs::write(target.join("README.md"), "mine\n").expect("written");
    fs::write(target.join("README.md.scaffold-new"), "half merged\n").expect("written");
    write(&target, &second()).expect("applied");
    write(&target, &tree(&[("README.md", "three\n")])).expect("applied");
    let read = |name: &str| fs::read_to_string(target.join(name)).expect("exists");
    assert_eq!(read("README.md"), "mine\n");
    assert_eq!(read("README.md.scaffold-new"), "half merged\n");
    assert_eq!(read("README.md.scaffold-new.2"), "two\n");
    assert_eq!(read("README.md.scaffold-new.3"), "three\n");
}

#[test]
fn a_changed_file_the_new_version_does_not_have_is_kept_and_forgotten() {
    let space = project();
    let target = space.path().join("demo");
    fs::write(target.join("docs/old/gone.md"), "mine\n").expect("written");
    let first_plan = plan(&target, &second()).expect("a plan");
    assert_eq!(changes(&first_plan, Change::Orphan), ["docs/old/gone.md"]);
    first_plan.apply(&|| true).expect("applied");
    assert!(target.join("docs/old/gone.md").is_file());
    let next = plan(&target, &second()).expect("a plan");
    assert_eq!(changes(&next, Change::Orphan), [""; 0]);
    assert!(next.is_empty());
}

#[test]
fn a_file_the_user_made_where_the_new_version_has_one_is_a_conflict() {
    let space = project();
    let target = space.path().join("demo");
    fs::create_dir_all(target.join("new/deep")).expect("created");
    fs::write(target.join("new/deep/file.md"), "mine\n").expect("written");
    write(&target, &second()).expect("applied");
    assert_eq!(
        fs::read(target.join("new/deep/file.md")).expect("kept"),
        b"mine\n"
    );
    assert!(target.join("new/deep/file.md.scaffold-new").is_file());
}

/// Scenario: generation-safety: Directory replaced by a link
#[cfg(unix)] // Windows: needs symbolic links, which a user may not create there by default.
#[test]
fn nothing_is_written_through_a_link() {
    let space = project();
    let target = space.path().join("demo");
    fs::rename(target.join("docs"), space.path().join("elsewhere")).expect("moved");
    std::os::unix::fs::symlink("../elsewhere", target.join("docs")).expect("linked");
    let error = refused(space.path(), &target, &second());
    assert!(error.contains("demo/docs"), "{error}");
}

#[cfg(unix)] // Windows: needs symbolic links, which a user may not create there by default.
#[test]
fn a_file_replaced_by_a_link_is_kept_like_any_other_change() {
    let space = project();
    let target = space.path().join("demo");
    fs::rename(target.join("README.md"), space.path().join("precious.md")).expect("moved");
    std::os::unix::fs::symlink("../precious.md", target.join("README.md")).expect("linked");
    write(&target, &second()).expect("applied");
    assert!(target.join("README.md").is_symlink());
    assert_eq!(
        fs::read(space.path().join("precious.md")).expect("kept"),
        b"one\n"
    );
}

/// Scenario: generation-safety: File changed after the plan
#[test]
fn a_file_that_changes_after_the_plan_stops_everything() {
    type Meddle = fn(&std::path::Path);
    let meddle: [Meddle; 4] = [
        |t| fs::write(t.join("run.sh"), "mine\n").expect("written"),
        |t| fs::remove_file(t.join("run.sh")).expect("removed"),
        |t| fs::write(t.join("new"), "mine\n").expect("written"),
        |t| {
            fs::create_dir_all(t.join("new/deep")).expect("created");
            fs::write(t.join("new/deep/file.md"), "mine\n").expect("written");
        },
    ];
    for meddle in meddle {
        let space = project();
        let target = space.path().join("demo");
        let plan = plan(&target, &second()).expect("a plan");
        meddle(&target);
        let before = picture(space.path());
        let error = plan.apply(&|| true).expect_err("must stop").to_string();
        assert!(error.contains("run.sh") || error.contains("new"), "{error}");
        assert_eq!(picture(space.path()), before);
    }
}

#[test]
fn a_plan_made_before_another_run_wrote_is_refused() {
    let space = project();
    let target = space.path().join("demo");
    let late = plan(&target, &second()).expect("a plan");
    write(&target, &second()).expect("the other run");
    let before = picture(space.path());
    let error = late.apply(&|| true).expect_err("refused");
    assert!(
        matches!(error, PlanError::ChangedMeanwhile { .. }),
        "{error}"
    );
    assert_eq!(picture(space.path()), before);
}

/// Scenario: generation-safety: Two runs at once on an existing project
#[test]
fn runs_at_once_on_a_project_leave_it_complete() {
    let complete = project();
    write(&complete.path().join("demo"), &second()).expect("applied");
    let complete = picture(complete.path());
    for _ in 0..200 {
        let space = project();
        let target = space.path().join("demo");
        let barrier = std::sync::Barrier::new(3);
        let done = std::thread::scope(|scope| {
            let runs: Vec<_> = (0..3)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        write(&target, &second()).is_ok()
                    })
                })
                .collect();
            let runs = runs.into_iter().map(|run| run.join().expect("no panic"));
            runs.filter(|done| *done).count()
        });
        assert!(done > 0);
        assert_eq!(picture(space.path()), complete);
    }
}
