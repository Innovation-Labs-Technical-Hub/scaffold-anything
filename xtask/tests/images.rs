//! A generated project in the containers its Compose profile `app` starts.

use std::net::TcpStream;
use std::path::PathBuf;
use std::process::Command;

/// Scenario: typescript-deployment: Built images
#[test]
#[ignore = "needs a project whose images run, and a browser"]
fn a_user_signs_in_and_only_the_web_app_can_be_reached() {
    let project = std::env::var_os("SCAFFOLD_PROJECT").expect("set by the task");
    // The browser tests of the project use what answers already.
    TcpStream::connect(("127.0.0.1", 3000)).expect("the web app runs");
    let service = TcpStream::connect(("127.0.0.1", 3001));
    assert!(service.is_err(), "the service can be reached");
    let ran = Command::new("bun")
        .args(["run", "e2e"])
        .current_dir(PathBuf::from(project).join("apps/web"))
        .status();
    assert!(ran.expect("bun runs").success());
}
