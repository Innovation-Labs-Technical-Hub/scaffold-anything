//! What the checks of a generated project must refuse. Each test breaks one
//! rule in a project `cargo xtask combinations` has created and installed, and
//! puts the project back in order.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// A created project and what a test did to it.
struct Broken {
    project: PathBuf,
    added: Vec<PathBuf>,
    /// Changed files with the text they had.
    changed: Vec<(PathBuf, String)>,
}

impl Broken {
    fn new(combination: &str) -> Self {
        let created = std::env::var_os("SCAFFOLD_COMBINATIONS").expect("set by the task");
        Self {
            project: PathBuf::from(created).join(combination),
            added: Vec::new(),
            changed: Vec::new(),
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

    /// Changes the one place in a file that reads `from`.
    fn edit(mut self, path: &str, from: &str, to: &str) -> Self {
        let full = self.project.join(path);
        let text = fs::read_to_string(&full).expect("a file of the project");
        assert_eq!(text.matches(from).count(), 1, "`{from}` in {path}");
        fs::write(&full, text.replace(from, to)).expect("written");
        self.changed.push((full, text));
        self
    }

    /// The output of a script of the project, which has to fail.
    fn refused_by(&self, script: &str) -> String {
        self.refused(".", &["run", script])
    }

    /// The output of the tests in one file of the service, which have to fail.
    fn refused_by_test(&self, file: &str) -> String {
        self.refused(SERVICE, &["run", "test", file])
    }

    fn refused(&self, directory: &str, arguments: &[&str]) -> String {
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

const SERVICE: &str = "services/api";
const MODULE: &str = "services/api/modules/broken/src";
const PROJECTS: &str = "services/api/modules/projects/src";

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

/// Checks that an import added to a project breaks the rule `name`.
fn assert_border(file: &str, import: &str, name: &str) {
    let broken = Broken::new("defaults").add(file, &format!("{import}\n"));
    let output = broken.refused_by("boundaries");
    assert!(output.contains(name), "`{import}` in {file}:\n{output}");
    assert!(output.contains(file), "{output}");
}

/// Scenario: typescript-workspace: Import into another module
#[test]
#[ignore = "needs an installed project"]
fn a_module_reaches_another_one_only_through_its_public_entry() {
    let file = format!("{PROJECTS}/application/broken.ts");
    for target in ["tasks/src/tables.ts", "tasks/src/application/tasks.ts"] {
        let import = format!("import * as x from '../../../{target}';\nexport {{ x }};");
        assert_border(&file, &import, "module-public-entry");
    }
}

/// Scenario: typescript-workspace: Raw database in a module
#[test]
#[ignore = "needs an installed project"]
fn a_module_reaches_the_database_only_through_the_door() {
    let file = format!("{PROJECTS}/adapters/broken.ts");
    for (import, name) in [
        ("import { Pool as x } from 'pg';", "only-what-exists"),
        (
            "import { sql as x } from 'drizzle-orm';",
            "database-only-through-the-door",
        ),
        (
            "import { connect as x } from '@repo/database/service';",
            "database-only-through-the-door",
        ),
        (
            "import { connect as x } from '../../../../../../libs/core/ts/database/src/connection.ts';",
            "database-only-through-the-door",
        ),
        (
            "import { createTestDatabase as x } from '@repo/database/testing';",
            "tests-stay-out",
        ),
    ] {
        assert_border(&file, &format!("{import}\nexport {{ x }};"), name);
    }
}

/// Scenario: typescript-workspace: Domain that knows an adapter
#[test]
#[ignore = "needs an installed project"]
fn the_domain_knows_no_library_and_no_adapter() {
    let file = format!("{PROJECTS}/domain/broken.ts");
    for import in [
        "import { projects as x } from '../tables.ts';",
        "import { databaseProjects as x } from '../adapters/database-projects.ts';",
        "import { Hono as x } from 'hono';",
    ] {
        let import = format!("{import}\nexport {{ x }};");
        assert_border(&file, &import, "domain-stands-alone");
    }
}

/// Breaks one line of the service and expects the named test to notice.
fn assert_noticed(file: &str, from: &str, to: &str, tests: &str, noticed_by: &str) {
    let broken = Broken::new("defaults").edit(file, from, to);
    let output = broken.refused_by_test(tests);
    assert!(output.contains(noticed_by), "{noticed_by}:\n{output}");
}

/// Scenario: typescript-service: No secret
#[test]
#[ignore = "needs an installed project"]
fn a_default_secret_would_be_noticed() {
    assert_noticed(
        "services/api/src/config.ts",
        "z.string().min(32, 'needs 32 random characters or more')",
        "z.string().default('not a secret at all')",
        "src/config.test.ts",
        "without a secret, or with a short one, there is no service",
    );
}

/// Scenario: typescript-service: Role of the owner
#[test]
#[ignore = "needs an installed project"]
fn a_service_with_the_rights_of_the_owner_would_be_noticed() {
    assert_noticed(
        "services/api/src/service.ts",
        "await refuseStrongRole(connection);",
        "void refuseStrongRole;",
        "src/app.test.ts",
        "the service does not run with the rights of the owner",
    );
}

/// Scenario: typescript-service: Request without a session
#[test]
#[ignore = "needs an installed project"]
fn a_route_without_a_session_would_be_noticed() {
    assert_noticed(
        "services/api/src/app.ts",
        "if (!actor) return problem(401, 'sign-in-needed');",
        "if (!actor) return next();",
        "src/app.test.ts",
        "without a session there is no data",
    );
}

/// Scenario: typescript-service: Request from another website
#[test]
#[ignore = "needs an installed project"]
fn a_missing_origin_check_would_be_noticed() {
    assert_noticed(
        "services/api/src/app.ts",
        "c.req.header('origin') !== webOrigin",
        "webOrigin === ''",
        "src/app.test.ts",
        "another website cannot use the session",
    );
}

/// Scenario: typescript-service: Data of somebody else
#[test]
#[ignore = "needs an installed project"]
fn a_query_that_forgets_the_owner_would_be_noticed() {
    assert_noticed(
        "services/api/modules/projects/src/adapters/database-projects.ts",
        "and(eq(projects.ownerId, ownerId), eq(projects.id, id))",
        "ownerId ? eq(projects.id, id) : undefined",
        "src/app.test.ts",
        "the project of somebody else looks like one that does not exist",
    );
}

/// Scenario: typescript-service: Statement that fails
#[test]
#[ignore = "needs an installed project"]
fn an_error_that_holds_values_would_be_noticed() {
    let broken = Broken::new("defaults").edit(
        "libs/core/ts/database/src/errors.ts",
        "if (!(error instanceof DrizzleQueryError)) return error;",
        "if (error) return error;",
    );
    let output = broken.refused("libs/core/ts/database", &["run", "test"]);
    assert!(output.contains("none of the values"), "{output}");
}

/// Scenario: typescript-service: Route changed without the description
#[test]
#[ignore = "needs an installed project"]
fn a_description_that_is_out_of_step_would_be_noticed() {
    assert_noticed(
        "services/api/contract/src/tasks.ts",
        "max(200)",
        "max(300)",
        "src/contract.test.ts",
        "run `bun run openapi`",
    );
}

/// Scenario: typescript-service: Table changed without a migration
#[test]
#[ignore = "needs an installed project"]
fn a_missing_migration_would_be_noticed() {
    assert_noticed(
        "services/api/modules/tasks/src/tables.ts",
        "title: text().notNull(),",
        "title: text().notNull(),\n    note: text(),",
        "src/contract.test.ts",
        "run `bun run migration`",
    );
}
