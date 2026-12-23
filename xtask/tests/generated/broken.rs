//! A created project and how a test breaks it.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// A created project and what a test did to it. It is put back in order when
/// this is dropped.
pub struct Broken {
    pub project: PathBuf,
    added: Vec<PathBuf>,
    /// Changed files with the text they had.
    changed: Vec<(PathBuf, String)>,
}

impl Broken {
    pub fn new(combination: &str) -> Self {
        let created = std::env::var_os("SCAFFOLD_COMBINATIONS").expect("set by the task");
        Self {
            project: PathBuf::from(created).join(combination),
            added: Vec::new(),
            changed: Vec::new(),
        }
    }

    /// Adds a file, with the directory it is in when that is missing.
    pub fn add(mut self, path: &str, text: &str) -> Self {
        let full = self.project.join(path);
        assert!(!full.exists(), "{path} belongs to the project");
        let missing = full
            .ancestors()
            .take_while(|p| !p.exists())
            .last()
            .expect("the file itself is missing");
        self.added.push(missing.to_path_buf());
        fs::create_dir_all(full.parent().expect("a directory")).expect("created");
        fs::write(full, text).expect("written");
        self
    }

    /// Changes the one place in a file that reads `from`.
    pub fn edit(mut self, path: &str, from: &str, to: &str) -> Self {
        let full = self.project.join(path);
        let text = fs::read_to_string(&full).expect("a file of the project");
        assert_eq!(text.matches(from).count(), 1, "`{from}` in {path}");
        fs::write(&full, text.replace(from, to)).expect("written");
        self.changed.push((full, text));
        self
    }

    /// Takes a file away.
    pub fn without(mut self, path: &str) -> Self {
        let full = self.project.join(path);
        let text = fs::read_to_string(&full).expect("a file of the project");
        fs::remove_file(&full).expect("removed");
        self.changed.push((full, text));
        self
    }

    /// The output of a script of the project, which has to fail.
    pub fn refused_by(&self, script: &str) -> String {
        self.refused(".", &["run", script])
    }

    /// The output of the tests in one file of the service, which have to fail.
    pub fn refused_by_test(&self, file: &str) -> String {
        self.refused(SERVICE, &["run", "test", file])
    }

    pub fn refused(&self, directory: &str, arguments: &[&str]) -> String {
        let script = arguments.join(" ");
        let ran = Command::new("bun")
            .args(arguments)
            .current_dir(self.project.join(directory))
            .env("NO_COLOR", "1")
            .output()
            .expect("bun runs");
        let output = [ran.stdout, ran.stderr].concat();
        let output = String::from_utf8_lossy(&output).into_owned();
        assert!(!ran.status.success(), "`{script}` passes:\n{output}");
        output
    }
}

impl Drop for Broken {
    fn drop(&mut self) {
        for path in &self.added {
            let removed = if path.is_dir() {
                fs::remove_dir_all(path)
            } else {
                fs::remove_file(path)
            };
            removed.expect("removed");
        }
        for (path, text) in self.changed.drain(..).rev() {
            fs::write(path, text).expect("put back");
        }
    }
}

/// Adds a file for each case (`path`, `code`, `reason`), and expects the lint to
/// refuse every one of them for its reason.
pub fn assert_lint_refuses(combination: &str, cases: &[(&str, &str, &str)]) {
    let broken = cases
        .iter()
        .fold(Broken::new(combination), |b, (path, code, _)| {
            b.add(path, &format!("{code}\n"))
        });
    let output = broken.refused_by("lint");
    for (path, code, reason) in cases {
        // What is told about a file ends where the next one begins.
        let mut told = output
            .split(path)
            .skip(1)
            .filter_map(|text| text.split("\napps/").next());
        assert!(
            told.any(|text| text.contains(reason)),
            "{path}: `{code}`:\n{output}"
        );
    }
}

pub const SERVICE: &str = "services/api";
pub const WEB: &str = "apps/web";

/// Breaks one line of a project (`file`, `from`, `to`) and expects the named
/// test to notice.
pub fn assert_noticed_in(
    combination: &str,
    (file, from, to): (&str, &str, &str),
    tests: &str,
    noticed_by: &str,
) {
    let broken = Broken::new(combination).edit(file, from, to);
    let output = broken.refused_by_test(tests);
    assert!(output.contains(noticed_by), "{noticed_by}:\n{output}");
}

/// Breaks one line of the web app and expects the named test to notice.
pub fn assert_noticed_by_web(file: &str, from: &str, to: &str, tests: &str, noticed_by: &str) {
    let broken = Broken::new("defaults").edit(&format!("{WEB}/{file}"), from, to);
    let output = broken.refused(WEB, &["run", "test", tests]);
    assert!(output.contains(noticed_by), "{noticed_by}:\n{output}");
}

/// The same as [`assert_noticed_in`] in the project with every default.
pub fn assert_noticed(file: &str, from: &str, to: &str, tests: &str, noticed_by: &str) {
    assert_noticed_in("defaults", (file, from, to), tests, noticed_by);
}
