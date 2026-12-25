//! A generated project in development: `bun run dev`, then a change in every
//! library a service uses, and in the service itself. Every service that uses
//! the file has to restart, told apart by the name Turborepo puts before each
//! line.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

const START: Duration = Duration::from_secs(120);
const RESTART: Duration = Duration::from_secs(30);
/// Where the service of a generated project listens.
const SERVICE: (&str, u16) = ("127.0.0.1", 3001);

/// What to change, each file with the services that load it.
type Watched = BTreeMap<PathBuf, BTreeSet<String>>;

/// Scenario: typescript-workspace: Library changed in development
#[test]
#[ignore = "needs a project that is set up, and a PostgreSQL server"]
fn a_change_in_a_library_restarts_the_service_that_uses_it() {
    let project = std::env::var_os("SCAFFOLD_PROJECT").expect("set by the task");
    let project = PathBuf::from(plain(Path::new(&project)));
    let files = watched(&project);
    assert!(
        TcpStream::connect(SERVICE).is_err(),
        "something answers on port {}: stop it first",
        SERVICE.1
    );
    let mut dev = Dev::start(&project);
    for service in files.values().flatten().collect::<BTreeSet<_>>() {
        assert!(
            dev.said(service, "\"event\":\"listening\"", START),
            "{service} did not start\n{}",
            dev.log
        );
    }
    let mut silent = Vec::new();
    for (number, (file, services)) in files.iter().enumerate() {
        // A watcher that has just started does not see the first change.
        thread::sleep(Duration::from_secs(2));
        let mark = format!("changed file number {number}.");
        dev.append(file, &format!("\nconsole.log('{mark}');\n"));
        let file = file.strip_prefix(&project).unwrap_or(file).display();
        for service in services {
            if !dev.said(service, &mark, RESTART) {
                silent.push(format!("{service} after a change of {file}"));
            }
        }
    }
    assert!(silent.is_empty(), "no restart of {silent:?}\n{}", dev.log);
    drop(dev);
    let ended = Instant::now() + RESTART;
    while TcpStream::connect(SERVICE).is_ok() {
        assert!(Instant::now() < ended, "the service did not end");
        thread::sleep(Duration::from_millis(200));
    }
}

/// The entry of every library a service uses, and the server of each service.
fn watched(project: &Path) -> Watched {
    let libraries: Vec<(String, PathBuf, Value)> = directories(&project.join("libs"))
        .iter()
        .map(|kind| kind.join("ts"))
        .filter(|ts| ts.is_dir())
        .flat_map(|ts| directories(&ts))
        .map(|path| {
            let manifest = manifest(&path);
            let name = manifest["name"].as_str().expect("a name").to_owned();
            (name, path, manifest)
        })
        .collect();
    let mut found = Watched::new();
    for service in directories(&project.join("services")) {
        let own = manifest(&service);
        assert!(own["scripts"]["dev"].is_string(), "{}", service.display());
        let service_name = own["name"].as_str().expect("a name").to_owned();
        let mut loads = |file| {
            let by = found.entry(file).or_default();
            by.insert(service_name.clone());
        };
        loads(service.join("src/server.ts"));
        let mut open = dependencies(&own);
        let mut used = BTreeSet::new();
        while let Some(name) = open.pop() {
            let library = libraries.iter().find(|(other, ..)| *other == name);
            if let Some((_, path, manifest)) = library.filter(|_| used.insert(name.clone())) {
                loads(path.join("src/index.ts"));
                open.extend(dependencies(manifest));
            }
        }
        assert!(!used.is_empty(), "{} uses no library", service.display());
    }
    assert!(!found.is_empty(), "the project has no service");
    found
}

/// Whether a line of `service` holds `text`.
fn heard(log: &str, service: &str, text: &str) -> bool {
    let prefix = format!("{service}:dev: ");
    log.lines()
        .filter_map(|line| line.strip_prefix(&prefix))
        .any(|said| said.contains(text))
}

#[test]
fn what_one_service_says_does_not_count_for_another() {
    let log = "@repo/api:dev: changed\n@repo/billing:dev: listening\n";
    assert!(heard(log, "@repo/api", "changed"));
    assert!(!heard(log, "@repo/billing", "changed"));
    assert!(!heard(log, "@repo/api", "listening"));
}

fn directories(of: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(of).unwrap_or_else(|error| panic!("{}: {error}", of.display()));
    entries
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.is_dir())
        .collect()
}

fn manifest(of: &Path) -> Value {
    let path = of.join("package.json");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn dependencies(manifest: &Value) -> Vec<String> {
    let named = manifest["dependencies"].as_object();
    named.map_or_else(Vec::new, |all| all.keys().cloned().collect())
}

/// The path without the prefix Windows puts before a canonical one, which the
/// tools of the project do not all read.
fn plain(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned()
}

/// `bun run dev` with what it has said; when dropped, ends it and puts the
/// changed files back.
struct Dev {
    child: Child,
    lines: Receiver<String>,
    log: String,
    changed: Vec<(PathBuf, Vec<u8>)>,
}

impl Dev {
    fn start(project: &Path) -> Self {
        let mut command = Command::new("bun");
        command
            .args(["run", "dev"])
            .current_dir(project)
            // On a CI server Turborepo would hold what a task says until it ends.
            .envs([("NO_COLOR", "1"), ("TURBO_LOG_ORDER", "stream")])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // A group of its own, so that it can be interrupted as a terminal does.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let mut child = command.spawn().expect("bun runs");
        let (sender, lines) = mpsc::channel();
        forward(child.stdout.take().expect("piped"), sender.clone());
        forward(child.stderr.take().expect("piped"), sender);
        Self {
            child,
            lines,
            log: String::new(),
            changed: Vec::new(),
        }
    }

    /// Whether `service` says `text` before the time is over.
    fn said(&mut self, service: &str, text: &str, within: Duration) -> bool {
        let end = Instant::now() + within;
        while !heard(&self.log, service, text) {
            let left = end.saturating_duration_since(Instant::now());
            let Ok(line) = self.lines.recv_timeout(left) else {
                return false;
            };
            self.log.push_str(&line);
            self.log.push('\n');
        }
        true
    }

    fn append(&mut self, file: &Path, text: &str) {
        let before = fs::read(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        self.changed.push((file.to_owned(), before.clone()));
        fs::write(file, [before.as_slice(), text.as_bytes()].concat()).expect("written");
    }
}

impl Drop for Dev {
    fn drop(&mut self) {
        let id = self.child.id().to_string();
        // Turborepo gives each server a group of its own and ends them itself
        // when it is interrupted. Windows ends the whole tree.
        let ended = if cfg!(windows) {
            Command::new("taskkill")
                .args(["/PID", &id, "/T", "/F"])
                .stdout(Stdio::null())
                .status()
        } else {
            Command::new("kill")
                .args(["-s", "INT", "--", &format!("-{id}")])
                .status()
        };
        if !ended.is_ok_and(|status| status.success()) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        for (file, before) in self.changed.drain(..) {
            let _ = fs::write(file, before);
        }
    }
}

fn forward(output: impl Read + Send + 'static, lines: Sender<String>) {
    thread::spawn(move || {
        for line in BufReader::new(output).split(b'\n').map_while(Result::ok) {
            let _ = lines.send(String::from_utf8_lossy(&line).into_owned());
        }
    });
}
