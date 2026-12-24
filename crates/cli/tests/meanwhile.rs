//! What happens to the directory while the command waits for its user.

// Windows: the sessions of `scaffold-pty-session` need a Unix pseudo-terminal.
#![cfg(target_os = "linux")]

mod support;

use std::fs;
use std::process::{Command, Stdio};

use scaffold_pty_session::Session;
use support::{SCAFFOLD, assert_same, picture, space, write};

/// Makes a directory that looks like a fresh repository.
fn repository(space: &tempfile::TempDir) -> std::path::PathBuf {
    let root = space.path().join("demo");
    fs::create_dir_all(root.join(".git")).expect("created");
    root
}

/// Scenario: generation-safety: Files appear while the questions are open
#[test]
fn files_that_appear_while_it_asks_are_found_before_anything_is_written() {
    // Before a question in the middle, and before the last one.
    for moment in ["Which license does the project have?", "Write the project?"] {
        let space = space();
        let root = repository(&space);
        let mut has_appeared = false;
        let mut session = Session::start(SCAFFOLD, &["new", "demo"], space.path(), &[], (100, 60));
        for question in [
            "What is the project called?",
            "Which license does the project have?",
            "Who holds the copyright?",
            "Which platforms does the project have?",
            "Does the product keep several customers apart?",
            "Write the project?",
        ] {
            if has_appeared && question == "Write the project?" {
                break; // It is refused instead of being reviewed.
            }
            session.wait_for_question(question);
            if question == moment {
                write(&root, "README.md", "mine\n");
                has_appeared = true;
            }
            session.send("\r");
        }
        assert_eq!(session.wait(), Some(1), "{}", session.screen());
        assert!(
            session.screen().contains("README.md"),
            "{}",
            session.screen()
        );
        let mut now = picture(&root);
        assert!(now.remove("README.md").is_some());
        let untouched = support::space();
        assert_same(&now, &picture(&repository(&untouched)));
    }
}

#[test]
fn ctrl_c_ends_a_run_that_waits_for_its_answers() {
    let space = space();
    let mut run = Command::new(SCAFFOLD)
        .args(["new", "demo", "--answers", "/dev/stdin"])
        .current_dir(space.path())
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("started");
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(run.try_wait().expect("asked").is_none(), "it waits");
    let id = run.id().to_string();
    let status = Command::new("sh")
        .args(["-c", "kill -TERM \"$0\"", &id])
        .status();
    assert!(status.expect("a shell").success());
    assert_eq!(run.wait().expect("ended").code(), None);
    assert_eq!(picture(space.path()).len(), 0);
}
