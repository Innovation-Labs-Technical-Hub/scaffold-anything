//! What a person does with a generated project, in a real browser. Its tests
//! are the browser tests of the project, which start the API and the web app.

#[cfg(unix)]
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::Command;
#[cfg(unix)]
use std::thread::sleep;
#[cfg(unix)]
use std::time::{Duration, Instant};

/// A script of a directory of the project.
fn script(directory: &str, arguments: &[&str]) -> Command {
    let project = std::env::var_os("SCAFFOLD_PROJECT").expect("set by the task");
    let mut command = Command::new("bun");
    command
        .arg("run")
        .args(arguments)
        .current_dir(PathBuf::from(project).join(directory));
    command
}

/// Runs the browser tests with this title, at every size of the screen.
fn assert_works(title: &str) {
    let ran = script("apps/web", &["e2e", "--grep", title]).status();
    assert!(ran.expect("bun runs").success(), "{title}");
}

/// Waits until the web app and the API both answer, or both do not.
#[cfg(unix)] // Used by the test of signals, which says why.
fn assert_servers(running: bool, when: &str) {
    let start = Instant::now();
    for port in [3000, 3001] {
        while TcpStream::connect(("localhost", port)).is_ok() != running {
            let waited = start.elapsed();
            assert!(waited < Duration::from_secs(60), "port {port}: {when}");
            assert!(
                running || waited < Duration::from_secs(5),
                "port {port}: {when}"
            );
            sleep(Duration::from_millis(100));
        }
    }
}

/// The sign-out of this test fails once, and then works.
///
/// Scenario: typescript-web: From sign-up to work
/// Scenario: typescript-web: Sign-out that fails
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

/// Scenario: typescript-web: Attempts counted before
#[test]
#[ignore = "needs a project, its containers and a browser"]
fn earlier_attempts_do_not_count() {
    assert_works("attempts counted before do not count, and too many are still refused");
}

/// Scenario: typescript-web: Docker on another machine
#[test]
#[ignore = "needs a project, its containers and a browser"]
fn attempts_are_cleared_on_this_machine_only() {
    assert_works("attempts are cleared through a Docker engine of this machine only");
}

/// Scenario: typescript-web: End of the browser tests
#[cfg(unix)] // Windows: has no process groups or `kill` to send Ctrl-C with.
#[test]
#[ignore = "needs a project, its containers and a browser"]
fn the_browser_tests_end_only_what_they_started() {
    use std::os::unix::process::CommandExt;
    use std::process::Child;

    // In a process group of its own, which gets the signal as from a terminal.
    let start = |mut command: Command| command.process_group(0).spawn().expect("bun runs");
    let interrupt = |mut child: Child| {
        let group = format!("-{}", child.id());
        let sent = Command::new("kill").args(["-INT", "--", &group]).status();
        assert!(sent.expect("kill runs").success());
        child.wait().expect("it ends")
    };
    let title = "buttons wait until they work";
    assert_servers(false, "stop what runs there, this test starts its own");

    assert_works(title);
    assert_servers(false, "still used after a success");

    let failing = script("apps/web", &["e2e", "--grep", title, "--timeout", "1"]).status();
    assert!(!failing.expect("bun runs").success(), "nothing takes 1 ms");
    assert_servers(false, "still used after a failure");

    let tests = start(script("apps/web", &["e2e"]));
    assert_servers(true, "not started by the tests");
    assert!(!interrupt(tests).success(), "the tests ended before Ctrl-C");
    assert_servers(false, "still used after Ctrl-C");

    let servers = start(script(".", &["dev"]));
    assert_servers(true, "not started for development");
    assert_works(title);
    assert_servers(true, "ended by tests that did not start it");
    interrupt(servers);
    assert_servers(false, "still used after the end of development");
}
