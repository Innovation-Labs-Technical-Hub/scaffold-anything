//! The terminal goes away under a run, as when its window is closed.

// Windows and macOS: closes a terminal of `scaffold-pty-session`, which is for Linux.
#![cfg(target_os = "linux")]

mod support;

use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use scaffold_pty_session::{Session, Signal};
use support::{SCAFFOLD, assert_same, outdated, picture, project, scaffold, space};
use tempfile::TempDir;

const NEW: &[&str] = &["new", "demo", "--default"];
const SIZE: (u16, u16) = (100, 60);
/// How long a run may outlive its terminal, on a busy machine too.
const PATIENCE: Duration = Duration::from_secs(10);
/// How many moments of a run are tried.
const MOMENTS: u32 = 20;

/// Closes the terminal and returns the exit code of the run.
fn code_after_closing(session: &mut Session) -> Option<i32> {
    session.close();
    session.wait_at_most(PATIENCE)
}

/// Scenario: generation-safety: Terminal closed at a question
#[test]
fn a_run_whose_terminal_is_closed_at_a_question_ends_and_writes_nothing() {
    // At the first question, at one after an answer, and at the last one.
    let name = "What is the project called?";
    for (arguments, answers, open) in [
        (&["new"][..], &[][..], name),
        (&["new"], &[(name, "Demo\r")], "In which directory?"),
        (
            &["new", "demo"],
            &[
                (name, "\r"),
                ("Which license does the project have?", "\r"),
                ("Who holds the copyright?", "\r"),
                ("Which platforms does the project have?", "\r"),
                ("Does the product keep several customers apart?", "\r"),
            ],
            "Write the project?",
        ),
    ] {
        let space = space();
        let mut session = Session::start(SCAFFOLD, arguments, space.path(), &[], SIZE);
        for (question, keys) in answers {
            session.wait_for_question(question);
            session.send(keys);
        }
        session.wait_for_question(open);
        assert_eq!(code_after_closing(&mut session), Some(130), "{open}");
        assert_eq!(picture(space.path()).len(), 0, "{open}");
    }
}

/// Scenario: generation-safety: Terminal closed without a signal
#[test]
fn a_run_that_no_signal_reaches_ends_with_its_terminal_too() {
    let space = space();
    // The shell gets the signal, as the first process of the terminal, and
    // keeps it to itself.
    let script = "trap '' HUP; \"$0\" new; exit $?";
    let arguments = ["-c", script, SCAFFOLD];
    let mut session = Session::start("sh", &arguments, space.path(), &[], SIZE);
    session.wait_for_question("What is the project called?");
    assert_eq!(code_after_closing(&mut session), Some(130));
    assert_eq!(picture(space.path()).len(), 0);
}

/// Answers the first question, closes the terminal after `pause`, and returns
/// the exit code.
fn code_after_an_answer(command: &str, arguments: &[&str], pause: Duration) -> Option<i32> {
    let space = space();
    let mut session = Session::start(command, arguments, space.path(), &[], SIZE);
    session.wait_for_question("What is the project called?");
    session.send("Demo\r");
    sleep(pause);
    let code = code_after_closing(&mut session);
    assert_eq!(picture(space.path()).len(), 0, "{command} {pause:?}");
    code
}

/// Scenario: generation-safety: Terminal closed between two questions
#[test]
fn a_run_whose_terminal_is_closed_right_after_an_answer_is_a_stopped_one() {
    const PAUSE: Duration = Duration::from_micros(50);
    const AT_ONCE: u32 = 8;
    // With the signal, and with a shell that keeps it to itself.
    let kept = ["-c", "trap '' HUP; \"$0\" new; exit $?", SCAFFOLD];
    for (command, arguments) in [(SCAFFOLD, &["new"][..]), ("sh", &kept)] {
        // Each run takes a second to end, so some wait side by side.
        thread::scope(|scope| {
            for first in 0..AT_ONCE {
                scope.spawn(move || {
                    for moment in (first..4 * MOMENTS).step_by(AT_ONCE as usize) {
                        let code = code_after_an_answer(command, arguments, PAUSE * moment);
                        assert_eq!(code, Some(130), "{command} {moment}");
                    }
                });
            }
        });
    }
}

/// Scenario: generation-safety: Told to end in the middle of a key
#[test]
fn a_run_that_waits_for_the_rest_of_a_key_can_be_told_to_end() {
    let space = space();
    let mut session = Session::start(SCAFFOLD, &["new"], space.path(), &[], SIZE);
    session.wait_for_question("What is the project called?");
    // The beginning of what an arrow key sends.
    session.send("\x1b[");
    sleep(Duration::from_millis(300));
    session.signal(Signal::TERM);
    assert_eq!(session.wait_at_most(PATIENCE), Some(130));
    assert!(session.screen().contains("Nothing was written"));
    assert!(session.is_in_normal_mode());
}

/// Starts a run in a terminal and closes that at many moments of its writing,
/// which begins when `staging` is there. Returns the codes the runs ended with,
/// each with the directory it left.
fn closed_while_writing(target: fn() -> TempDir, staging: &str) -> Vec<(Option<i32>, TempDir)> {
    let start = |space: &TempDir| {
        let session = Session::start(SCAFFOLD, NEW, space.path(), &[], SIZE);
        let start = Instant::now();
        while !space.path().join(staging).exists() {
            assert!(start.elapsed() < PATIENCE, "it does not begin to write");
            std::hint::spin_loop();
        }
        session
    };
    let space = target();
    let mut whole = start(&space);
    let begun = Instant::now();
    whole.wait();
    let time = begun.elapsed();
    let runs = (0..MOMENTS).map(|moment| {
        let space = target();
        let mut session = start(&space);
        sleep(time * moment / MOMENTS);
        (code_after_closing(&mut session), space)
    });
    runs.collect()
}

/// Scenario: generation-safety: Terminal closed while writing
#[test]
fn a_new_project_is_absent_or_complete_when_the_terminal_is_closed() {
    let complete = picture(project().path());
    let runs = closed_while_writing(space, ".demo.scaffold-staging");
    for (code, space) in &runs {
        match code {
            Some(0) => assert_same(&picture(space.path()), &complete),
            Some(130) => assert_eq!(picture(space.path()).len(), 0),
            other => panic!("ended with {other:?}"),
        }
    }
    assert!(runs.iter().any(|(code, _)| *code == Some(130)));
}

/// Scenario: generation-safety: Terminal closed while writing
#[test]
fn a_changed_project_is_put_back_when_the_terminal_is_closed() {
    let before = picture(outdated().path());
    let finished = outdated();
    assert_eq!(scaffold(finished.path(), NEW).code, Some(3));
    let finished = picture(finished.path());
    let runs = closed_while_writing(outdated, "demo/.scaffold-staging");
    for (code, space) in &runs {
        match code {
            Some(3) => assert_same(&picture(space.path()), &finished),
            Some(130) => assert_same(&picture(space.path()), &before),
            other => panic!("ended with {other:?}"),
        }
    }
    assert!(runs.iter().any(|(code, _)| *code == Some(130)));
}
