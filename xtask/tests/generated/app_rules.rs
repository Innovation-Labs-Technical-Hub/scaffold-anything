//! What the lint refuses in an app, and what it lets through.

use std::process::Command;

use crate::broken::{Broken, assert_lint_refuses};

const PROJECT: &str = "mobile";
const APP: &str = "apps/mobile";

/// Scenario: typescript-mobile: Request sent past the client
#[test]
#[ignore = "needs an installed project"]
fn only_the_composition_sends_a_request() {
    let client = "through the client of the contract";
    let itself = "Use the name itself";
    assert_lint_refuses(
        PROJECT,
        &[
            (
                "apps/mobile/src/features/account/ui/broken-a.ts",
                "export const x = () => fetch('/api/projects');",
                client,
            ),
            (
                "apps/mobile/src/components/broken-b.ts",
                "export const x = () => new XMLHttpRequest();",
                client,
            ),
            (
                "apps/mobile/src/app/broken-c.ts",
                "export const x = () => fetch('/api/projects');",
                client,
            ),
            (
                "apps/mobile/src/lib/broken-d.ts",
                "export const x = () => fetch('/api/projects');",
                client,
            ),
            (
                "apps/mobile/src/features/projects/domain/broken-e.ts",
                "export const x = () => globalThis.fetch('/api/projects');",
                itself,
            ),
            (
                "apps/mobile/src/lib/broken-f.ts",
                "export { fetch } from 'expo/fetch';",
                client,
            ),
            (
                "apps/mobile/src/hooks/broken-g.ts",
                "export const x = () => fetch('/api/projects');",
                client,
            ),
        ],
    );
}

/// Scenario: typescript-mobile: Module of the phone past its library
#[test]
#[ignore = "needs an installed project"]
fn a_module_of_the_phone_stays_behind_a_port() {
    let port = "behind a port";
    assert_lint_refuses(
        PROJECT,
        &[
            (
                "apps/mobile/src/lib/broken-a.ts",
                "import { requireNativeModule } from 'expo';\nexport const x = requireNativeModule('ExpoSecureStore');",
                port,
            ),
            (
                "apps/mobile/src/lib/broken-b.ts",
                "export { requireNativeModule } from 'expo-modules-core';",
                port,
            ),
            (
                "apps/mobile/src/features/account/ui/broken-c.ts",
                "import { Settings } from 'react-native';\nexport const x = () => Settings.set({ session: '' });",
                port,
            ),
            (
                "apps/mobile/src/app/broken-d.ts",
                "const load = require;\nexport const x = load('expo-secure-store');",
                "Use an import statement",
            ),
            (
                "apps/mobile/src/lib/broken-e.ts",
                "export const x = require('expo-secure-store');",
                "Use an import statement",
            ),
            (
                "apps/mobile/src/lib/broken-f.ts",
                "import * as Native from 'react-native';\nexport const x = () => Native.Settings.set({});",
                "Name what you import",
            ),
        ],
    );
}

/// Scenario: typescript-mobile: Picture in the app
#[test]
#[ignore = "needs an installed project"]
fn a_picture_belongs_to_the_app() {
    let picture = |path: &str| {
        format!(
            "import {{ Image }} from 'react-native';\n\nexport const Logo = () => <Image source={{require('{path}')}} />;\n"
        )
    };
    let broken = Broken::new(PROJECT)
        .add(
            "apps/mobile/assets/logo.png",
            "what is in it does not matter",
        )
        .add(
            "apps/mobile/src/components/logo.tsx",
            &picture("../../assets/logo.png"),
        )
        .add(
            "apps/mobile/src/features/projects/ui/logo.tsx",
            &picture("../../../../assets/logo.png"),
        );
    for (directory, script) in [(".", "lint"), (".", "boundaries"), (APP, "typecheck")] {
        let ran = Command::new("bun")
            .args(["run", script])
            .current_dir(broken.project.join(directory))
            .status();
        assert!(ran.expect("bun runs").success(), "{script}");
    }
}

/// Scenario: typescript-web: Page that sends a request itself
#[test]
#[ignore = "needs an installed project"]
fn only_the_files_for_it_send_a_request_or_keep_something() {
    let client = "through the client of the contract";
    let itself = "Use the name itself";
    let store = "Every script of the page can read it";
    assert_lint_refuses(
        PROJECT,
        &[
            (
                "apps/web/src/lib/broken-a.ts",
                "export const x = () => fetch('/api/projects');",
                client,
            ),
            (
                "apps/web/src/routes/-broken-b.ts",
                "export const x = () => fetch('/api/projects');",
                client,
            ),
            (
                "apps/web/src/features/tasks/broken-c.ts",
                "export const x = () => globalThis.fetch('/api/projects');",
                itself,
            ),
            (
                "apps/web/src/features/tasks/broken-d.ts",
                "export const x = () => navigator.sendBeacon('/api/projects');",
                client,
            ),
            (
                "apps/web/src/components/broken-e.ts",
                "export const x = () => window.localStorage;",
                itself,
            ),
            (
                "apps/web/src/lib/broken-f.ts",
                "export const x = () => indexedDB.open('x');",
                store,
            ),
            (
                "apps/web/src/lib/broken-g.ts",
                "const { fetch: ask } = window;\nexport const x = ask;",
                itself,
            ),
        ],
    );
}
