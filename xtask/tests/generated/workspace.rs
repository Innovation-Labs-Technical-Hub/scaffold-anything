//! The borders inside the workspace, kept by lint and boundary check.

use std::process::Command;

use crate::broken::Broken;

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
pub fn assert_border(file: &str, import: &str, name: &str) {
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
