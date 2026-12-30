//! The step that runs the flow on an emulator, run as the workflow has it. The
//! server that gives the app its code is a stand-in that does what was observed
//! of the real one: started with `--localhost`, it answers 403 to the address
//! the emulator uses, unless it was told to be behind a proxy.

use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

const WORKFLOWS: [&str; 2] = [
    ".github/workflows/platforms.yml",
    "modules/stack/mobile/ts/expo/project/.github/workflows/mobile.yml",
];
const SWITCH: &str = "EXPO_PACKAGER_PROXY_URL";
const EMULATOR: &str = "10.0.2.2:8081";

/// `bun`, as far as the step uses it. The flow asks for the code as the app on
/// the emulator does.
const BUN: &str = r#"#!/usr/bin/env bash
case "$*" in
  *" start")
    printf '%s' "${EXPO_PACKAGER_PROXY_URL:-}" > "${RUNNER_TEMP}/starting"
    mv "${RUNNER_TEMP}/starting" "${RUNNER_TEMP}/started"
    [ -e "${RUNNER_TEMP}/ends" ] && exit 1
    while [ -e "${RUNNER_TEMP}/alive" ]; do sleep 0.1; done
    ;;
  *" e2e")
    touch "${RUNNER_TEMP}/flow-ran"
    code="$(curl --silent --output /dev/null --max-time 10 --write-out '%{http_code}' \
      --header 'Host: 10.0.2.2:8081' "${STAND_IN}/status")"
    [ "${code}" = 200 ] || { echo "Unable to load script (${code})"; exit 1; }
    ;;
esac
"#;

#[derive(Clone, Copy, PartialEq)]
enum Server {
    /// Answers after this many connections that it closes without a word.
    AnswersAfter(usize),
    Refuses,
    Silent,
    /// Its process ends at once, and nothing answers.
    Ends,
}

struct Ran {
    passed: bool,
    used: bool,
    said: String,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn depth(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The lines of the step `Use the app`, comments left out.
fn step(workflow: &str) -> Vec<String> {
    let mut lines = workflow
        .lines()
        .skip_while(|line| line.trim() != "- name: Use the app");
    let first = lines.next().expect("a step that uses the app");
    let rest = lines.take_while(|line| line.trim().is_empty() || depth(line) > depth(first));
    std::iter::once(first)
        .chain(rest)
        .filter(|line| !line.trim().is_empty() && !line.trim().starts_with('#'))
        .map(|line| line[depth(first).min(line.len())..].to_owned())
        .collect()
}

/// What the step sets, and what it runs.
fn parts(workflow: &str) -> (Vec<(String, String)>, String) {
    let lines = step(workflow);
    let run = lines
        .iter()
        .position(|line| line.trim() == "run: |")
        .expect("a script");
    let settings = lines[..run]
        .iter()
        .filter(|line| depth(line) == 4)
        .filter_map(|line| line.trim().split_once(": "))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    let script = lines[run + 1..]
        .iter()
        .map(|line| line.get(4..).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");
    (settings, script + "\n")
}

/// The `bash` of Git on Windows: the one Windows finds by itself belongs to
/// another system.
fn bash() -> PathBuf {
    if !cfg!(windows) {
        return "bash".into();
    }
    let git = Command::new("git")
        .arg("--exec-path")
        .output()
        .expect("git");
    let of_git = String::from_utf8(git.stdout).expect("a path");
    let home = Path::new(of_git.trim()).ancestors().nth(3).expect("Git");
    home.join("bin/bash.exe")
}

fn answer(mut stream: TcpStream, server: Server, started: &Path, seen: &AtomicUsize) {
    stream.set_nonblocking(false).expect("a blocking stream");
    let mut request = Vec::new();
    let mut byte = [0];
    while !request.ends_with(b"\r\n\r\n") && stream.read(&mut byte).is_ok_and(|n| n == 1) {
        request.push(byte[0]);
    }
    let request = String::from_utf8_lossy(&request).to_lowercase();
    let Ok(behind) = fs::read_to_string(started) else {
        return;
    };
    // As the real server: only the emulator's name is refused, and only the
    // status has a route.
    let host = format!("host: {EMULATOR}");
    let by_emulator = request.lines().any(|line| line == host);
    let refused = by_emulator && (server == Server::Refuses || behind.is_empty());
    let settled = if !request.starts_with("get /status ") {
        "404 Not Found"
    } else if refused {
        "403 Forbidden"
    } else {
        "200 OK"
    };
    let status = match server {
        Server::Refuses => settled,
        // A server that is late closes a connection, or says it is not ready.
        Server::AnswersAfter(late) => match seen.fetch_add(1, Ordering::SeqCst) {
            asked if asked >= late => settled,
            asked if asked % 2 == 1 => "503 Service Unavailable",
            _ => return,
        },
        Server::Silent | Server::Ends => return,
    };
    let response = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    // The other side may be gone; the step says what it made of that.
    let _ = stream.write_all(response.as_bytes());
}

fn run(workflow: &str, server: Server) -> Ran {
    let directory = tempfile::tempdir().expect("a directory");
    let temp = directory.path();
    let bun = temp.join("bun");
    fs::write(&bun, BUN).expect("bun");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&bun, fs::Permissions::from_mode(0o755)).expect("a program");
    }
    fs::write(temp.join("alive"), "").expect("alive");
    if server == Server::Ends {
        fs::write(temp.join("ends"), "").expect("ends");
    }

    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let address = format!("http://{}", listener.local_addr().expect("an address"));
    listener.set_nonblocking(true).expect("a listener");
    let done = Arc::new(AtomicBool::new(false));
    let serving = {
        let (done, started) = (Arc::clone(&done), temp.join("started"));
        thread::spawn(move || {
            let seen = AtomicUsize::new(0);
            while !done.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => answer(stream, server, &started, &seen),
                    Err(_) => thread::sleep(Duration::from_millis(20)),
                }
            }
        })
    };

    let (settings, script) = parts(&read(workflow));
    // The stand-in listens elsewhere, and nobody waits two minutes for a test.
    let limit = if server == Server::Silent {
        "-ge 3 ]"
    } else {
        "-ge 120 ]"
    };
    for replaced in ["http://localhost:8081/status", "-ge 120 ]"] {
        assert!(script.contains(replaced), "{workflow} lacks `{replaced}`");
    }
    let script = script
        .replace("http://localhost:8081", &address)
        .replace("-ge 120 ]", limit);
    fs::write(temp.join("step.sh"), script).expect("the step");
    let mut path = OsString::from(temp);
    path.push(if cfg!(windows) { ";" } else { ":" });
    path.push(std::env::var_os("PATH").expect("PATH"));
    let output = Command::new(bash())
        .arg("-e")
        .arg("step.sh")
        .current_dir(temp)
        .env_remove(SWITCH)
        .envs(settings)
        .env("PATH", path)
        .env("RUNNER_TEMP", ".")
        .env("STAND_IN", &address)
        .output()
        .expect("bash");

    let used = temp.join("flow-ran").exists();
    fs::remove_file(temp.join("alive")).expect("alive");
    done.store(true, Ordering::SeqCst);
    serving.join().expect("the stand-in");
    let mut said = String::from_utf8_lossy(&output.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&output.stderr));
    Ran {
        passed: output.status.success(),
        used,
        said,
    }
}

/// Scenario: typescript-mobile: Server that answers the emulator
#[test]
fn the_flow_runs_once_the_server_answers_the_emulator() {
    for workflow in WORKFLOWS {
        for closed in [0, 3] {
            let ran = run(workflow, Server::AnswersAfter(closed));
            assert!(
                ran.passed && ran.used,
                "{workflow}, {closed} unanswered:\n{}",
                ran.said
            );
        }
    }
}

fn fails_without_the_flow(server: Server, message: &str) {
    for workflow in WORKFLOWS {
        let ran = run(workflow, server);
        assert!(!ran.passed && !ran.used, "{workflow}:\n{}", ran.said);
        assert!(
            ran.said.contains(&format!("::error::{message}")),
            "{workflow} does not say `{message}`:\n{}",
            ran.said
        );
    }
}

/// Scenario: typescript-mobile: Server that refuses the emulator
#[test]
fn a_refused_emulator_fails_the_step_by_name() {
    fails_without_the_flow(Server::Refuses, "Metro refuses the emulator: 403");
}

/// Scenario: typescript-mobile: Server that ends before it answers
#[test]
fn a_server_that_ends_fails_the_step_by_name() {
    fails_without_the_flow(Server::Ends, "Metro ended before it answered");
}

/// Scenario: typescript-mobile: Server that never answers
#[test]
fn a_silent_server_fails_the_step_after_the_limit() {
    fails_without_the_flow(Server::Silent, "Metro did not answer in 120 seconds");
}

fn files(directory: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(directory).expect("a directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.push(path);
        }
    }
    found
}

fn settings_lines(text: &str) -> usize {
    text.lines()
        .filter(|line| !line.trim_start().starts_with('#') && line.contains(SWITCH))
        .count()
}

/// Scenario: typescript-mobile: Server checked everywhere else
#[test]
fn only_the_step_of_the_flow_switches_the_check_off() {
    for workflow in WORKFLOWS {
        let text = read(workflow);
        let lines = step(&text);
        let run = lines
            .iter()
            .position(|line| line == "  run: |")
            .expect("a script");
        assert!(
            lines[run + 1..].iter().all(|line| depth(line) >= 4),
            "{workflow} has a key after the script"
        );
        let expected = [
            "- name: Use the app".to_owned(),
            "  env:".to_owned(),
            format!("    {SWITCH}: http://{EMULATOR}"),
        ];
        assert_eq!(lines[..run], expected, "{workflow}");
        assert_eq!(
            settings_lines(&text),
            1,
            "{workflow} sets {SWITCH} elsewhere"
        );
        for other in ["REACT_NATIVE_PACKAGER_HOSTNAME", "start:lan", "--lan"] {
            assert!(!text.contains(other), "{workflow} has {other}");
        }
    }
    let modules = root().join("modules");
    for file in files(&modules) {
        if file.ends_with("mobile.yml") || file.ends_with("README.md") {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap_or_default();
        for switch in [SWITCH, "REACT_NATIVE_PACKAGER_HOSTNAME"] {
            assert!(!text.contains(switch), "{} has {switch}", file.display());
        }
    }
    let package = read("modules/stack/mobile/ts/expo/files/package.json");
    assert!(package.contains("\"start\": \"expo start --localhost\","));
}
