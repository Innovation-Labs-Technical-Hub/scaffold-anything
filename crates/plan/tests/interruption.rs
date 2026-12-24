//! Runs that end in the middle.
//!
//! "Killed" is tested at every step: this test program starts itself again,
//! and the copy ends without any cleaning up at the step it was told.

mod support;

use std::cell::Cell;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Barrier;

use scaffold_plan::{Plan, PlanError, State, Target, restore};
use support::{first, picture, plan, project, second, space, write};

const CHILD: &str = "PLAN_TEST_CHILD";
const DIES: i32 = 9;

/// Not a test of its own: the part of the tests below that gets killed.
#[test]
fn child() {
    let Ok(order) = env::var(CHILD) else { return };
    let (steps, target) = order.split_once(' ').expect("two parts");
    let left = Cell::new(steps.parse::<u32>().expect("a number"));
    let plan = plan(Path::new(target), &second()).expect("a plan");
    plan.apply(&|| {
        if left.get() == 0 {
            std::process::exit(DIES);
        }
        left.set(left.get() - 1);
        true
    })
    .expect("applied");
}

/// Applies the second version and dies before the given step. Returns whether
/// it died; otherwise there was no such step.
fn die_at(step: u32, target: &Path, here: &Path) -> bool {
    let status = Command::new(env::current_exe().expect("this program"))
        .args(["--exact", "child", "--quiet"])
        .envs([(CHILD, format!("{step} {}", target.display()))])
        .current_dir(here)
        .stdout(std::process::Stdio::null())
        .status()
        .expect("started");
    assert!(status.success() || status.code() == Some(DIES), "{status}");
    !status.success()
}

/// Scenario: generation-safety: Killed at any moment while creating
#[test]
fn a_new_project_killed_at_any_step_is_absent_or_complete() {
    let done = space();
    write(&done.path().join("demo"), &second()).expect("created");
    let done = picture(&done.path().join("demo"));
    for is_empty_directory in [false, true] {
        let mut step = 0_u32;
        loop {
            let space = space();
            let target = space.path().join("demo");
            if is_empty_directory {
                fs::create_dir(&target).expect("created");
            }
            let died = die_at(step, &target, space.path());
            assert_eq!(target.exists(), is_empty_directory || !died);
            assert_eq!(picture(&target).is_empty(), died);
            // The next run is not disturbed by what is left.
            write(&target, &second()).expect("created");
            assert_eq!(picture(&target), done);
            assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 1);
            if !died {
                break;
            }
            step += 1;
        }
        assert!(step > 5, "only {step} steps");
    }
}

/// Scenario: generation-safety: Killed while changing an existing directory
#[test]
fn a_change_killed_at_any_step_is_undone_by_the_next_run() {
    let mut undone = 0;
    let mut step = 0;
    loop {
        let space = project();
        let target = space.path().join("demo");
        fs::write(target.join("same.md"), "mine\n").expect("written");
        let before = picture(space.path());
        if !die_at(step, &target, space.path()) {
            break;
        }
        step += 1;
        let found = Target::inspect(&target).expect("accepted");
        if let State::Unfinished = found.state() {
            undone += 1;
            assert!(matches!(
                Plan::new(&found, &second()),
                Err(PlanError::Unfinished { .. })
            ));
            let kept = restore(&found).expect("undone");
            assert_eq!(kept.len(), 0);
            assert_eq!(picture(space.path()), before);
        }
        write(&target, &second()).expect("applied");
        assert!(!target.join(".scaffold-staging").exists());
        assert_eq!(fs::read(target.join("same.md")).expect("kept"), b"mine\n");
    }
    assert!(undone > 5, "only {undone} of {step} steps had to be undone");
}

/// Scenario: generation-safety: Something else beside a killed run
#[test]
fn a_file_of_somebody_else_does_not_hide_a_killed_run() {
    let mut undone = 0;
    for step in 0..100 {
        let space = project();
        let target = space.path().join("demo");
        let before = picture(space.path());
        if !die_at(step, &target, space.path()) {
            assert!(undone > 5, "only {undone} runs had to be undone");
            return;
        }
        let staging = target.join(".scaffold-staging");
        if !staging.join("journal.toml").exists() {
            continue;
        }
        fs::write(staging.join(".DS_Store"), "somebody's").expect("written");
        let found = Target::inspect(&target).expect("accepted");
        assert!(matches!(found.state(), State::Unfinished));
        restore(&found).expect("undone");
        undone += 1;
        let left: Vec<String> = picture(&staging).into_keys().collect();
        assert_eq!(left, [".DS_Store", "lock"]);
        let mut now = picture(space.path());
        now.retain(|name, _| !name.contains(".scaffold-staging"));
        assert_eq!(now, before);
        write(&target, &second()).expect("it is no obstacle later");
        assert!(staging.join(".DS_Store").exists());
    }
    panic!("the change never ended");
}

/// Scenario: generation-safety: Another run still working
#[test]
fn a_run_that_is_still_working_is_not_called_killed() {
    let space = project();
    let target = space.path().join("demo");
    let journal = target.join(".scaffold-staging/journal.toml");
    let looked = Cell::new(0);
    let plan = plan(&target, &second()).expect("a plan");
    plan.apply(&|| {
        if journal.exists() {
            looked.set(looked.get() + 1);
            let error = Target::inspect(&target).expect_err("busy");
            assert!(matches!(error, PlanError::Busy { .. }), "{error}");
        }
        true
    })
    .expect("applied");
    assert!(looked.get() > 5);
}

#[test]
fn a_run_in_the_current_directory_is_undone_too() {
    for step in 0..40 {
        let space = space();
        if !die_at(step, space.path(), space.path()) {
            assert!(step > 5);
            return;
        }
        let found = Target::inspect(space.path()).expect("accepted");
        if let State::Unfinished = found.state() {
            restore(&found).expect("undone");
            assert_eq!(picture(space.path()).len(), 0);
        }
        write(space.path(), &second()).expect("created");
    }
    panic!("the change never ended");
}

#[test]
fn what_somebody_changed_after_a_killed_run_is_kept() {
    // Late enough that every file is in place.
    let mut last = 0;
    loop {
        let space = project();
        if !die_at(last, &space.path().join("demo"), space.path()) {
            break;
        }
        last += 1;
    }
    let space = project();
    let target = space.path().join("demo");
    assert!(die_at(last - 1, &target, space.path()));
    fs::write(target.join("README.md"), "mine\n").expect("written");
    let found = Target::inspect(&target).expect("accepted");
    let kept = restore(&found).expect("undone");
    assert_eq!(kept.len(), 1);
    assert!(kept[0].ends_with("README.md"));
    assert_eq!(fs::read(target.join("README.md")).expect("kept"), b"mine\n");
    assert_eq!(
        fs::read(target.join("docs/guide.md")).expect("restored"),
        b"guide one\n"
    );
}

/// Scenario: generation-safety: Interrupted run
#[test]
fn a_run_told_to_stop_at_any_step_leaves_no_trace() {
    for existing in [false, true] {
        let mut step = 0_u32;
        loop {
            let space = if existing { project() } else { space() };
            let target = space.path().join("demo");
            let before = picture(space.path());
            let left = Cell::new(step);
            let result = plan(&target, &second()).expect("a plan").apply(&|| {
                let go_on = left.get() > 0;
                left.set(left.get().saturating_sub(1));
                go_on
            });
            if result.is_ok() {
                break;
            }
            assert!(matches!(result, Err(PlanError::Interrupted)), "{result:?}");
            assert_eq!(picture(space.path()), before);
            step += 1;
        }
        assert!(step > 5, "only {step} steps");
    }
}

/// Scenario: generation-safety: Two runs at once
#[test]
fn of_two_runs_at_once_one_completes_and_the_other_changes_nothing() {
    let complete = space();
    write(&complete.path().join("demo"), &first()).expect("created");
    let complete = picture(complete.path());
    for _ in 0..50 {
        let space = space();
        let target = space.path().join("demo");
        let barrier = Barrier::new(3);
        let results: Vec<bool> = std::thread::scope(|scope| {
            let runs: Vec<_> = (0..3)
                .map(|_| {
                    scope.spawn(|| {
                        let plan = plan(&target, &first()).expect("a plan");
                        barrier.wait();
                        plan.apply(&|| true).is_ok()
                    })
                })
                .collect();
            runs.into_iter()
                .map(|run| run.join().expect("no panic"))
                .collect()
        });
        assert_eq!(results.iter().filter(|ok| **ok).count(), 1, "{results:?}");
        assert_eq!(picture(space.path()), complete);
    }
}

/// Scenario: generation-safety: Directory without write permission
#[cfg(unix)] // Windows: has no Unix permission bits to set or read.
#[test]
fn a_directory_that_is_closed_is_named_and_nothing_is_left() {
    use std::os::unix::fs::PermissionsExt as _;
    let set = |path: &Path, mode| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("set");
    };
    // A closed parent, a closed empty target, a closed directory of a project.
    let parent = space();
    let closed = parent.path().join("closed");
    fs::create_dir(&closed).expect("created");
    set(&closed, 0o555);
    if fs::write(closed.join("probe"), "").is_ok() {
        // Whoever may write everywhere cannot see this.
        fs::remove_file(closed.join("probe")).expect("removed");
        return;
    }
    let error = support::refused(parent.path(), &closed.join("demo"), &first());
    assert!(error.contains("closed"), "{error}");
    let error = support::refused(parent.path(), &closed, &first());
    assert!(error.contains("closed"), "{error}");
    set(&closed, 0o755);

    let space = project();
    let docs = space.path().join("demo/docs");
    set(&docs, 0o555);
    let error = support::refused(space.path(), &space.path().join("demo"), &second());
    assert!(error.contains("docs"), "{error}");
    set(&docs, 0o755);
}

#[cfg(unix)] // Windows: has no Unix permission bits to set or read.
#[test]
fn an_empty_directory_with_a_closed_parent_is_filled() {
    use std::os::unix::fs::PermissionsExt as _;
    let space = space();
    let parent = space.path().join("parent");
    fs::create_dir_all(parent.join("demo")).expect("created");
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o555)).expect("set");
    let result = write(&parent.join("demo"), &first());
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o755)).expect("set");
    result.expect("filled");
    assert!(parent.join("demo/README.md").is_file());
    assert_eq!(fs::read_dir(&parent).expect("readable").count(), 1);
}
