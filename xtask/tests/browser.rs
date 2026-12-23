//! What a person does with a generated project, in a real browser. Its tests
//! are the browser tests of the project, which start the API and the web app.

use std::path::PathBuf;
use std::process::Command;

/// Runs the browser tests with this title, at every size of the screen.
fn assert_works(title: &str) {
    let project = std::env::var_os("SCAFFOLD_PROJECT").expect("set by the task");
    let ran = Command::new("bun")
        .args(["run", "e2e", "--grep", title])
        .current_dir(PathBuf::from(project).join("apps/web"))
        .status();
    assert!(ran.expect("bun runs").success(), "{title}");
}

/// Scenario: typescript-web: From sign-up to work
#[test]
#[ignore = "needs a project, its containers and a browser"]
fn somebody_signs_up_and_works() {
    assert_works("somebody signs up, works, signs out and comes back to the same page");
}

/// Scenario: typescript-web: Forgotten password
#[test]
#[ignore = "needs a project, its containers and a browser"]
fn somebody_replaces_a_forgotten_password() {
    assert_works("a forgotten password is replaced with the link from the mail");
}

/// Scenario: typescript-web: Form used too early
#[test]
#[ignore = "needs a project, its containers and a browser"]
fn a_form_that_is_not_ready_sends_nothing() {
    assert_works("a password cannot be sent before the page is ready to send it");
}

/// Scenario: typescript-web: Button pressed too early
#[test]
#[ignore = "needs a project, its containers and a browser"]
fn a_button_waits_until_it_works() {
    assert_works("buttons wait until they work");
}
