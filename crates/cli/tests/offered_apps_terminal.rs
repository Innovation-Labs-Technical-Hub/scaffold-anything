//! The mobile and the desktop app, chosen in the questions.

// Windows and macOS: types into a terminal of `scaffold-pty-session`, which is for Linux.
#![cfg(target_os = "linux")]

mod support;

use scaffold_pty_session::Session;
use support::{SCAFFOLD, done, picture, space};

const DOWN: &str = "\x1b[B";
/// Wide enough that no line of a question wraps.
const SIZE: (u16, u16) = (200, 60);
const PLATFORMS: &str = "Which platforms does the project have?";

/// A run of `scaffold new demo` that stands at the question about platforms.
fn at_the_platforms(directory: &std::path::Path) -> Session {
    let mut session = Session::start(SCAFFOLD, &["new", "demo"], directory, &[], SIZE);
    for question in [
        "What is the project called?",
        "Which license does the project have?",
        "Who holds the copyright?",
    ] {
        session.wait_for_question(question);
        session.send("\r");
    }
    session.wait_for_question(PLATFORMS);
    session
}

/// Marks these rows, counted from the first, and answers.
fn mark(session: &mut Session, rows: &[usize]) {
    let mut at = 0;
    for row in rows {
        session.send(&DOWN.repeat(row - at));
        session.send(" ");
        at = *row;
    }
    session.send("\r");
}

/// Scenario: question-flow: Apps in the questions
/// Scenario: question-flow: Apps chosen alone and together
#[test]
fn each_app_and_both_are_marked_in_the_questions_and_created() {
    // The rows of the back end and the web app are marked from the start.
    for (rows, apps) in [
        (&[2][..], &["mobile"][..]),
        (&[3], &["desktop"]),
        (&[2, 3], &["mobile", "desktop"]),
    ] {
        let space = space();
        let mut session = at_the_platforms(space.path());
        mark(&mut session, rows);
        session.wait_for_question("Does the product keep several customers apart?");
        session.send("\r");
        session.wait_for_question("Write the project?");
        session.send("\r");
        assert_eq!(session.wait(), Some(0), "{apps:?}:\n{}", session.screen());
        for app in ["mobile", "desktop"] {
            let has = space.path().join("demo/apps").join(app).is_dir();
            assert_eq!(has, apps.contains(&app), "{apps:?}: apps/{app}");
        }
        done(space.path(), &["doctor", "demo"]);
    }
}

/// Scenario: question-flow: App without what it needs
#[test]
fn an_app_marked_without_the_web_app_is_asked_again() {
    for app in [2, 3] {
        let space = space();
        let mut session = at_the_platforms(space.path());
        // Takes the mark from the web app and puts one on the app.
        mark(&mut session, &[1, app]);
        session.wait_for("needs `web`");
        session.wait_for_question(PLATFORMS);
        assert_eq!(picture(space.path()).len(), 0);
    }
}
