//! What the checks of a generated project must refuse. Each test breaks one
//! rule in a project `cargo xtask combinations` has created and installed, and
//! puts the project back in order.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// A created project and what a test added to it.
struct Broken {
    project: PathBuf,
    added: Vec<PathBuf>,
}

impl Broken {
    fn new(combination: &str) -> Self {
        let created = std::env::var_os("SCAFFOLD_COMBINATIONS").expect("set by the task");
        Self {
            project: PathBuf::from(created).join(combination),
            added: Vec::new(),
        }
    }

    /// Adds a file, with the directory it is in when that is missing.
    fn add(mut self, path: &str, text: &str) -> Self {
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

    /// The output of a script of the project, which has to fail.
    fn refused_by(&self, script: &str) -> String {
        let ran = Command::new("bun")
            .args(["run", script])
            .current_dir(&self.project)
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
    }
}

const MODULE: &str = "services/api/modules/broken/src";

/// Scenario: typescript-workspace: Syntax that leaves a module
#[test]
#[ignore = "needs an installed project"]
fn every_way_out_of_a_module_is_refused_by_the_lint() {
    for (code, reason) in [
        (
            "export const x = import('./y.ts');",
            "names what it imports at the top",
        ),
        ("export const x = import.meta.url;", "where it is stored"),
        (
            "export const x = (() => 1).constructor;",
            "code made from text",
        ),
        (
            "export const x = (() => 1)['constructor'];",
            "code made from text",
        ),
        (
            "export const { constructor: x } = () => 1;",
            "code made from text",
        ),
        ("export const x = new Function('return 1');", "Function"),
        ("export const x = eval('1');", "noGlobalEval"),
        (
            "import x = require('node:fs');\nexport { x };",
            "Use an import statement",
        ),
        (
            "import x from './y.json' with { type: 'json' };\nexport { x };",
            "imports code only",
        ),
        (
            "declare const x: string;\nexport { x };",
            "Declaring a name",
        ),
        (
            "declare global {\n  interface A {}\n}\nexport {};",
            "Declaring a name",
        ),
        (
            "export namespace X {\n  export const x = 1;\n}",
            "noNamespace",
        ),
        ("export const x = require('node:fs');", "noCommonJs"),
        ("export const x = globalThis;", "globalThis"),
        ("export const x = Reflect.ownKeys({});", "Reflect"),
        ("export const x = process.pid;", "process"),
        ("export const x = Bun.version;", "Bun"),
        ("export const x = fetch('https://example.com');", "fetch"),
        (
            "export const x = new WebSocket('wss://example.com');",
            "WebSocket",
        ),
    ] {
        let broken = Broken::new("defaults").add(&format!("{MODULE}/x.ts"), &format!("{code}\n"));
        let output = broken.refused_by("lint");
        assert!(
            output.contains(reason),
            "`{code}` is not refused for `{reason}`:\n{output}"
        );
    }
}

/// Scenario: typescript-workspace: Silenced check in a module
#[test]
#[ignore = "needs an installed project"]
fn a_comment_that_silences_a_check_is_refused_in_a_module() {
    let code = "// biome-ignore lint/style/noRestrictedGlobals: just this once\n\
                export const x = fetch;\n";
    let broken = Broken::new("defaults").add(&format!("{MODULE}/x.ts"), code);
    let output = broken.refused_by("lint");
    assert!(output.contains("may not silence a check"), "{output}");
    assert!(output.contains("modules/broken/src/x.ts:1"), "{output}");
}

/// Scenario: typescript-workspace: Fresh project passes
#[test]
#[ignore = "needs an installed project"]
fn a_fresh_project_passes_its_own_check() {
    let unbroken = Broken::new("defaults");
    let ran = Command::new("bun")
        .args(["run", "check"])
        .current_dir(&unbroken.project)
        .status();
    assert!(ran.expect("bun runs").success());
}
