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
        assert!(
            lint_says(&output, path, reason),
            "{path}: `{code}`:\n{output}"
        );
    }
}

/// Whether the lint says `reason` about the file at `path`. A finding is a line
/// that starts with its file, with the indented and empty lines below it.
fn lint_says(output: &str, path: &str, reason: &str) -> bool {
    let mut is_about_path = false;
    output.lines().any(|line| {
        if line.starts_with(|first: char| !first.is_whitespace()) {
            is_about_path = names(line, path);
        }
        is_about_path && line.contains(reason)
    })
}

/// Whether the first word of a line is `path`, alone or with a place in it.
/// Windows writes the path with `\`.
fn names(line: &str, path: &str) -> bool {
    let word = line.split_whitespace().next().unwrap_or_default();
    let file = word.replace('\\', "/");
    file.strip_prefix(path)
        .is_some_and(|place| place.is_empty() || place.starts_with(':'))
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

#[cfg(test)]
mod tests {
    use super::lint_says;

    /// What the lint prints, in its own shape and with fewer lines.
    const PRINTED: &str = "\
$ biome check --error-on-warnings .
apps/web/src/lib/broken-a.ts:1:24 lint/style/noRestrictedGlobals ━━━━━━━━━━

  × Do not use the global variable fetch.
  
  > 1 │ import 'apps/web/src/lib/broken-c.ts';
  
  i Send requests through the client.
  

apps/web/src/lib/broken-b.ts:1:1 plugin ━━━━━━━━━━

  × Use the name itself.
  

services/api/src/broken.ts:1:1 plugin ━━━━━━━━━━

  × Only said about a service.
  

check ━━━━━━━━━━

  × Some errors were emitted.
";

    const A: &str = "apps/web/src/lib/broken-a.ts";
    const B: &str = "apps/web/src/lib/broken-b.ts";

    /// The output as Linux and as Windows write it.
    fn on_both_systems() -> [String; 2] {
        let windows = PRINTED
            .replace("\napps/web/src/lib/", "\napps\\web\\src\\lib\\")
            .replace("\nservices/api/src/", "\nservices\\api\\src\\");
        [PRINTED.to_owned(), windows]
    }

    #[test]
    fn a_refusal_counts_for_its_own_file_with_either_separator() {
        for output in on_both_systems() {
            assert!(lint_says(&output, A, "through the client"), "{output}");
            assert!(lint_says(&output, B, "Use the name itself"), "{output}");
        }
    }

    #[test]
    fn a_refusal_of_another_file_does_not_count() {
        for output in on_both_systems() {
            for (path, reason) in [
                // Of the next file.
                (A, "Use the name itself"),
                // Of a file that is not below `apps`.
                (B, "Only said about a service"),
                // Of the summary.
                (B, "Some errors were emitted"),
                // Of a file that only quotes the path.
                ("apps/web/src/lib/broken-c.ts", "through the client"),
                // Of a file whose path starts with this one.
                ("apps/web/src/lib/broken-a.t", "through the client"),
            ] {
                assert!(!lint_says(&output, path, reason), "{path}:\n{output}");
            }
        }
    }

    #[test]
    fn a_refusal_on_the_line_of_the_file_counts() {
        let output = "apps/web/src/lib/broken-a.ts:3: a module may not silence a check: x\n";
        assert!(lint_says(output, A, "may not silence a check"));
        assert!(!lint_says(output, B, "may not silence a check"));
    }
}
