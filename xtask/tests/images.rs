//! A generated project in the containers its Compose profile `app` starts.

use std::fs;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn project() -> PathBuf {
    let project = std::env::var_os("SCAFFOLD_PROJECT").expect("set by the task");
    PathBuf::from(project)
}

/// Scenario: typescript-deployment: Built images
#[test]
#[ignore = "needs a project whose images run, and a browser"]
fn a_user_signs_in_and_only_the_web_app_can_be_reached() {
    // The browser tests of the project use what answers already.
    TcpStream::connect(("127.0.0.1", 3000)).expect("the web app runs");
    let service = TcpStream::connect(("127.0.0.1", 3001));
    assert!(service.is_err(), "the service can be reached");
    let ran = Command::new("bun")
        .args(["run", "e2e"])
        .current_dir(project().join("apps/web"))
        .status();
    assert!(ran.expect("bun runs").success());
}

/// Fails, and names the files, when the user of an image cannot read one of its
/// files, or could change one.
const READ_AND_NOT_OWN: &str =
    "find /app -type f -exec cat {} + > /dev/null && ! find /app ! -user root | grep .";

/// The Dockerfile of every app and service, from the root of the project.
fn dockerfiles(project: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for parts in ["apps", "services"] {
        for part in fs::read_dir(project.join(parts)).into_iter().flatten() {
            let name = part.expect("readable").file_name();
            let file = format!("{parts}/{}/Dockerfile", name.to_string_lossy());
            if project.join(&file).is_file() {
                found.push(file);
            }
        }
    }
    found.sort();
    found
}

/// Builds an image from the sources as they are where only their owner may read
/// them, as after `umask 077`.
fn build_from_private_files(project: &Path, dockerfile: &str, image: &str) {
    let mut sources = Command::new("tar")
        .args(["--create", "--mode=u=rwX,go="])
        // As Docker sends them: nothing belongs to the user of the image.
        .args(["--owner=0", "--group=0", "--numeric-owner"])
        // What `.dockerignore` leaves out as well.
        .args(["node_modules", "dist", ".turbo", ".git", ".env*"].map(|n| format!("--exclude={n}")))
        .arg(".")
        .current_dir(project)
        .stdout(Stdio::piped())
        .spawn()
        .expect("tar runs");
    let built = Command::new("docker")
        .args([
            "build", "--quiet", "--tag", image, "--file", dockerfile, "-",
        ])
        .stdin(sources.stdout.take().expect("piped"))
        .status();
    assert!(built.expect("Docker runs").success(), "{dockerfile}");
    assert!(sources.wait().expect("ended").success(), "{dockerfile}");
}

/// Scenario: typescript-deployment: Images of private files
#[test]
#[ignore = "needs a project and Docker"]
fn the_user_of_every_image_can_read_what_is_in_it() {
    let project = project();
    let dockerfiles = dockerfiles(&project);
    assert_ne!(dockerfiles.len(), 0, "the project has images");
    let mut refused = Vec::new();
    for dockerfile in dockerfiles {
        let image = "scaffold-images-of-private-files";
        build_from_private_files(&project, &dockerfile, image);
        let read = Command::new("docker")
            .args(["run", "--rm", "--network", "none", image, "sh", "-c"])
            .arg(READ_AND_NOT_OWN)
            .output()
            .expect("Docker runs");
        let removed = Command::new("docker")
            .args(["image", "rm", image])
            .stdout(Stdio::null())
            .status();
        assert!(removed.expect("Docker runs").success(), "{dockerfile}");
        if !read.status.success() {
            let said = [read.stderr, read.stdout].concat();
            refused.push(format!("{dockerfile}: {}", String::from_utf8_lossy(&said)));
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}
