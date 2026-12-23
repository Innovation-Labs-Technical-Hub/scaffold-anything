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
        ("export const x = new Worker('x.js');", "Worker"),
        ("console.log('x');\nexport {};", "noConsole"),
        (
            "export declare const process: { pid: number };",
            "Declaring a name",
        ),
        (
            "export declare function fetch(url: string): void;",
            "Declaring a name",
        ),
        (
            "export const x = (() => 1)?.constructor;",
            "code made from text",
        ),
        (
            "export const x = (() => 1)[`constructor`];",
            "code made from text",
        ),
        (
            "export const x = Object.getOwnPropertyDescriptor({}, 'constructor');",
            "code made from text",
        ),
        (
            "export const x = f\\u0065tch('https://example.com');",
            "Write the letters of a name",
        ),
        (
            "export const x = (() => 1).constr\\u0075ctor;",
            "Write the letters of a name",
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

/// Scenario: typescript-workspace: File the checks would not read
#[test]
#[ignore = "needs an installed project"]
fn a_file_that_a_check_passes_over_is_refused() {
    let module = "services/api/modules/projects";
    let code = "export const x = process.pid;\n";
    let off = "{ \"root\": false, \"extends\": \"//\", \"linter\": { \"enabled\": false } }\n";
    let alias = "{ \"compilerOptions\": { \"paths\": { \"hono/x\": [\"./x.ts\"] } } }\n";
    for (file, text, reason) in [
        ("x.ts", code, "process"),
        (".hidden/x.ts", code, "process"),
        ("src/migrations/x.ts", code, "process"),
        ("src/x.gen.ts", "export const x = 1;\n", "pass over files"),
        ("src/x.mts", "export const x = 1;\n", "code in .ts files"),
        ("biome.jsonc", off, "biome.jsonc at the root"),
        ("settings.json", alias, "does not follow this"),
        ("../../tsconfig.x.json", alias, "does not follow this"),
    ] {
        let broken = Broken::new("defaults").add(&format!("{module}/{file}"), text);
        let output = broken.refused_by("lint");
        assert!(output.contains(reason), "{file}: {reason}:\n{output}");
    }
}

/// Scenario: typescript-workspace: Network handed on
#[test]
#[ignore = "needs an installed project"]
fn the_contract_and_the_kernel_hand_no_network_on() {
    let code = "export const call = (url: string) => fetch(url);\n";
    for directory in ["services/api/contract/src", "libs/core/ts/kernel/src"] {
        let broken = Broken::new("defaults").add(&format!("{directory}/x.ts"), code);
        let output = broken.refused_by("lint");
        assert!(output.contains("through a port"), "{directory}:\n{output}");
    }
}

/// Scenario: typescript-workspace: Document in a module
#[test]
#[ignore = "needs an installed project"]
fn documents_and_tests_of_a_module_are_free() {
    let test = "import { expect, test } from 'vitest';\n\n\
                test('a type error', () => {\n  \
                // @ts-expect-error: a number is no text\n  \
                const text: string = 1;\n  \
                expect(text).toMatch(/[\\u0020-\\u007e]|1/);\n});\n";
    let more = Broken::new("defaults")
        .add("services/api/modules/projects/README.md", "# Projects\n")
        .add("services/api/modules/projects/src/x.test.ts", test)
        .add(
            "services/api/modules/projects/src/__snapshots__/x.test.ts.snap",
            "// Vitest Snapshot v1\n",
        );
    let ran = Command::new("bun")
        .args(["run", "lint"])
        .current_dir(&more.project)
        .status();
    assert!(ran.expect("bun runs").success());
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
    assert_border_in("defaults", file, import, name);
}

/// The same in the project of another combination.
pub fn assert_border_in(combination: &str, file: &str, import: &str, name: &str) {
    let broken = Broken::new(combination).add(file, &format!("{import}\n"));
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

/// Scenario: typescript-workspace: Way around through another file
#[test]
#[ignore = "needs an installed project"]
fn a_border_holds_also_through_another_file() {
    for (file, target, name) in [
        (
            "services/api/contract/src/broken.ts",
            "../../../../libs/core/ts/database/src/connection.ts",
            "contract-stands-alone",
        ),
        (
            "libs/core/ts/kernel/src/broken.ts",
            "../../database/src/connection.ts",
            "kernel-stands-alone",
        ),
        (
            "apps/web/src/lib/broken.ts",
            "../../../../tools/lock-file.mjs",
            "code-in-its-place",
        ),
        (
            "apps/web/src/features/tasks/broken.ts",
            "../../router.tsx",
            "features-stay-apart",
        ),
        (
            "services/api/modules/projects/src/adapters/broken.ts",
            "hono/adapter",
            "module-imports-from-a-short-list",
        ),
        (
            "services/api/modules/projects/src/adapters/broken.ts",
            "hono/client",
            "module-imports-from-a-short-list",
        ),
        (
            "services/api/modules/projects/broken.ts",
            "../../../../.dependency-cruiser.cjs",
            "code-in-its-place",
        ),
    ] {
        let import = format!("import * as x from '{target}';\nexport {{ x }};");
        assert_border(file, &import, name);
    }
    for code in [
        "export const x = import.meta.glob('../projects/*.ts');\n",
        "const name = 'projects';\nexport const x = import(`../${name}/index.ts`);\n",
    ] {
        let broken = Broken::new("defaults").add("apps/web/src/features/tasks/broken.ts", code);
        let output = broken.refused_by("lint");
        assert!(
            output.contains("Name one file"),
            "`{code}` passes:\n{output}"
        );
    }
}
