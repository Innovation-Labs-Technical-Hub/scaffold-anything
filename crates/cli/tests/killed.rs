//! Real kills at many moments, spread over the time a run takes.

// Windows and macOS: kills runs and watches them with `scaffold-pty-session`, which is for Linux.
#![cfg(target_os = "linux")]

mod support;

use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use scaffold_pty_session::{Session, Signal};
use support::{SCAFFOLD, assert_same, done, edit, picture, project, scaffold, space};

/// How many moments are tried for each kind of target.
const MOMENTS: u32 = 120;

/// The time one run takes here and now.
fn duration(run: impl Fn()) -> Duration {
    let start = Instant::now();
    run();
    start.elapsed()
}

/// Starts a run and kills it after `delay`. Returns whether it was still alive.
fn kill_after(delay: Duration, directory: &Path, arguments: &[&str]) -> bool {
    kill_when(|_| sleep(delay), directory, arguments)
}

/// Starts a run and kills it once `moment` returns.
fn kill_when(moment: impl Fn(&mut Child), directory: &Path, arguments: &[&str]) -> bool {
    let mut child = Command::new(SCAFFOLD)
        .args(arguments)
        .current_dir(directory)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("started");
    moment(&mut child);
    child.kill().expect("killed");
    child.wait().expect("ended").code().is_none()
}

/// Waits until a run begins to change files, or has ended.
fn change_begins(run: &mut Child, journal: &Path) {
    while !journal.exists() && run.try_wait().expect("asked").is_none() {
        std::hint::spin_loop();
    }
}

const NEW: &[&str] = &["new", "demo", "--default"];

#[test]
fn a_new_project_is_absent_or_complete_whenever_the_run_is_killed() {
    let complete = picture(project().path());
    let time = duration(|| drop(project()));
    let (mut absent, mut present) = (0, 0);
    for moment in 0..MOMENTS {
        let space = space();
        let is_empty_directory = moment % 2 == 1;
        if is_empty_directory {
            fs::create_dir(space.path().join("demo")).expect("created");
        }
        kill_after(time * moment / MOMENTS, space.path(), NEW);
        let target = space.path().join("demo");
        if picture(&target).is_empty() {
            assert_eq!(target.exists(), is_empty_directory);
            absent += 1;
        } else {
            assert_same(&picture(&target), &picture_below(&complete, "demo"));
            present += 1;
        }
        // Whatever is left, the next run completes and cleans up.
        done(space.path(), NEW);
        assert_same(&picture(space.path()), &complete);
    }
    assert!(
        absent > 0,
        "every one of {present} runs was already complete"
    );
}

fn picture_below(
    picture: &std::collections::BTreeMap<String, (String, Vec<u8>)>,
    directory: &str,
) -> std::collections::BTreeMap<String, (String, Vec<u8>)> {
    let below = |name: &String| Some(name.strip_prefix(directory)?.strip_prefix('/')?.to_owned());
    picture
        .iter()
        .filter_map(|(name, what)| Some((below(name)?, what.clone())))
        .collect()
}

/// A project whose answers were changed by hand, so that a run updates most
/// of its files, creates some, and has to keep one the user edited.
fn outdated() -> tempfile::TempDir {
    let space = project();
    let root = space.path().join("demo");
    edit(
        &root,
        ".scaffold/answers.toml",
        "name = \"demo\"",
        "name = \"Order Desk\"",
    );
    edit(
        &root,
        ".scaffold/answers.toml",
        "license = \"mit\"",
        "license = \"apache-2.0\"",
    );
    fs::remove_dir_all(root.join(".agents/skills")).expect("removed");
    edit(&root, "AGENTS.md", "# AGENTS.md", "# My own words");
    space
}

/// Scenario: project-check: Interrupted run found
#[test]
fn a_changed_project_is_put_back_whenever_the_run_is_killed() {
    let finished = outdated();
    let time = duration(|| {
        let ran = scaffold(finished.path(), NEW);
        assert_eq!(ran.code, Some(3), "{ran:?}");
    });
    let finished = picture(finished.path());
    let mut undone = 0;
    for moment in 0..MOMENTS {
        let space = outdated();
        let before = picture(space.path());
        let journal = space.path().join("demo/.scaffold-staging/journal.toml");
        // Changing the files is a small part of a run, most of which reads and
        // compares. Every second kill therefore waits for that part.
        if moment % 2 == 0 {
            kill_after(time * moment / MOMENTS, space.path(), NEW);
        } else {
            let into_the_change = time / 50 * moment / MOMENTS;
            let begun = |run: &mut Child| {
                change_begins(run, &journal);
                sleep(into_the_change);
            };
            kill_when(begun, space.path(), NEW);
        }
        if journal.exists() {
            undone += 1;
            let ran = scaffold(space.path(), &["doctor", "demo"]);
            assert_eq!(ran.code, Some(1), "{ran:?}");
            assert!(ran.stdout.contains("Run `scaffold new demo`"), "{ran:?}");
            // The run that undoes the change is killed as well, sometimes.
            if moment % 3 == 0 {
                kill_after(time * (moment % 7) / 10, space.path(), NEW);
            }
        }
        // Answers for something else: this run restores the files and stops.
        fs::write(
            space.path().join("other.toml"),
            "schema = 1\n[project]\nyear = 1999\n",
        )
        .expect("written");
        let ran = scaffold(space.path(), &["new", "demo", "--answers", "other.toml"]);
        assert_eq!(ran.code, Some(1), "{ran:?}");
        fs::remove_file(space.path().join("other.toml")).expect("removed");
        let mut now = picture(space.path());
        // A run killed before its first step or after its last one leaves the
        // directory it prepared files in.
        now.retain(|name, _| !name.starts_with("demo/.scaffold-staging"));
        if now != finished {
            assert_same(&now, &before);
        }
        let ran = scaffold(space.path(), NEW);
        assert_eq!(ran.code, Some(3), "{ran:?}");
        assert_same(&picture(space.path()), &finished);
    }
    assert!(undone > 0, "no run was killed in the middle of the change");
}

/// Scenario: generation-safety: Ctrl+C while writing
#[test]
fn a_run_that_is_told_to_stop_cleans_up_before_it_ends() {
    let complete = picture(project().path());
    let time = duration(|| drop(project()));
    let mut stopped = 0;
    for moment in 0..MOMENTS / 2 {
        let space = space();
        let mut session = Session::start(SCAFFOLD, NEW, space.path(), &[], (80, 24));
        sleep(time * moment * 2 / MOMENTS);
        session.signal(if moment % 2 == 0 {
            Signal::INT
        } else {
            Signal::TERM
        });
        match session.wait() {
            Some(0) => assert_same(&picture(space.path()), &complete),
            Some(130) => {
                stopped += 1;
                assert!(session.screen().contains("Nothing was written"));
                assert_eq!(picture(space.path()).len(), 0);
            }
            // Ended by the signal before it began to listen.
            None => assert_eq!(picture(space.path()).len(), 0),
            other => panic!("{other:?}: {}", session.screen()),
        }
    }
    assert!(stopped > 0, "no run was stopped while it was writing");
}

#[test]
fn several_runs_at_once_bring_a_project_up_to_date() {
    let finished = outdated();
    scaffold(finished.path(), NEW);
    let finished = picture(finished.path());
    for round in 0..60 {
        let space = outdated();
        let runs: Vec<_> = (0..2 + round % 2)
            .map(|_| {
                Command::new(SCAFFOLD)
                    .args(NEW)
                    .current_dir(space.path())
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .expect("started")
            })
            .collect();
        let codes: Vec<Option<i32>> = runs
            .into_iter()
            .map(|mut run| run.wait().expect("ended").code())
            .collect();
        // Those that did it kept the edited file; the others said why not.
        assert!(codes.contains(&Some(3)), "{codes:?}");
        assert!(codes.iter().all(|c| matches!(c, Some(1 | 3))), "{codes:?}");
        assert_same(&picture(space.path()), &finished);
    }
}

#[test]
fn of_several_runs_at_once_one_creates_the_project() {
    let complete = picture(project().path());
    for _ in 0..20 {
        let space = space();
        let runs: Vec<_> = (0..4)
            .map(|_| {
                Command::new(SCAFFOLD)
                    .args(NEW)
                    .current_dir(space.path())
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .expect("started")
            })
            .collect();
        let codes: Vec<Option<i32>> = runs
            .into_iter()
            .map(|mut run| run.wait().expect("ended").code())
            .collect();
        // One that starts late finds a complete project, which is fine too.
        assert!(codes.contains(&Some(0)), "{codes:?}");
        assert!(codes.iter().all(|c| matches!(c, Some(0 | 1))), "{codes:?}");
        assert_same(&picture(space.path()), &complete);
    }
}
