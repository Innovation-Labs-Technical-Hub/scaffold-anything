//! The borders of the mobile app, and what its tests notice.

use std::fs;
use std::process::Command;

use crate::broken::Broken;
use crate::workspace::assert_border_in;

const PROJECT: &str = "mobile";
const APP: &str = "apps/mobile";

fn assert_borders(cases: &[(&str, &str, &str)]) {
    for (file, target, rule) in cases {
        let import = format!("import * as x from '{target}';\nexport {{ x }};");
        assert_border_in(PROJECT, &format!("{APP}/src/{file}"), &import, rule);
    }
}

/// Breaks one line of the app and expects the named test to notice.
fn assert_noticed((file, from, to): (&str, &str, &str), tests: &str, noticed_by: &str) {
    let broken = Broken::new(PROJECT).edit(&format!("{APP}/{file}"), from, to);
    let output = broken.refused(APP, &["run", "test", tests]);
    let noticed = output
        .lines()
        .any(|l| l.contains("●") && l.contains(noticed_by));
    assert!(noticed, "{noticed_by}:\n{output}");
}

const SCREENS: &str = "src/screens.test.tsx";
const COMPOSITION: &str = "src/composition.test.ts";
const FLOW: &str = "flow.test.js";

/// Scenario: typescript-mobile: Screen without a session
#[test]
#[ignore = "needs an installed project"]
fn a_screen_for_members_shown_to_anybody_would_be_noticed() {
    assert_noticed(
        ("src/app/_layout.tsx", "guard={isMember}", "guard={true}"),
        SCREENS,
        "without a session there is the sign-in",
    );
}

/// Scenario: typescript-mobile: Signing out
#[test]
#[ignore = "needs an installed project"]
fn a_sign_out_that_leaves_something_would_be_noticed() {
    assert_noticed(
        (
            "src/features/account/application/accounts.ts",
            "client.setQueryData(SESSION, null);",
            "",
        ),
        SCREENS,
        "signing out leads to the sign-in",
    );
    assert_noticed(
        (
            "src/features/account/adapters/better-auth-accounts.ts",
            "await answered(client.signOut())",
            "await client.getSession()",
        ),
        COMPOSITION,
        "nothing after signing out",
    );
}

/// Scenario: typescript-mobile: Session on the phone
#[test]
#[ignore = "needs an installed project"]
fn a_session_with_less_protection_would_be_noticed() {
    assert_noticed(
        (
            "src/platform/session-store.ts",
            "SecureStore.WHEN_UNLOCKED_THIS_DEVICE_ONLY",
            "SecureStore.AFTER_FIRST_UNLOCK",
        ),
        COMPOSITION,
        "the session goes into the secure store",
    );
}

/// Scenario: typescript-mobile: App for others without https
#[test]
#[ignore = "needs an installed project"]
fn a_session_sent_without_https_would_be_noticed() {
    assert_noticed(
        (
            "src/platform/api-origin.ts",
            "!(isDevelopment && protocol === 'http:')",
            "protocol !== 'http:'",
        ),
        "src/platform/api-origin.test.ts",
        "sends its session over https only",
    );
}

/// Scenario: typescript-mobile: Session kept somewhere else
#[test]
#[ignore = "needs an installed project"]
fn only_an_adapter_reaches_the_secure_store_and_the_sign_in() {
    assert_borders(&[
        (
            "features/account/ui/broken.ts",
            "expo-secure-store",
            "session-behind-a-port",
        ),
        (
            "lib/broken.ts",
            "better-auth/client",
            "session-behind-a-port",
        ),
        (
            "app/broken.ts",
            "@better-auth/expo/client",
            "session-behind-a-port",
        ),
    ]);
}

/// Scenario: typescript-mobile: Request of the app
#[test]
#[ignore = "needs an installed project"]
fn a_request_without_the_name_of_the_app_would_be_noticed() {
    assert_noticed(
        (
            "src/platform/send.ts",
            "headers.set('expo-origin', `${scheme}://`);",
            "void scheme;",
        ),
        COMPOSITION,
        "every request names this app",
    );
}

/// Scenario: typescript-mobile: Phone that does not reach the service
#[test]
#[ignore = "needs an installed project"]
fn an_answer_that_a_phone_cannot_make_would_be_noticed() {
    assert_noticed(
        (
            "src/platform/send.ts",
            "new Response(JSON.stringify({ code: 'api-unreachable' }), {",
            "Response.json({ code: 'api-unreachable' }, {",
        ),
        COMPOSITION,
        "a phone without a network",
    );
}

/// Scenario: typescript-mobile: Link in a mail
#[test]
#[ignore = "needs an installed project"]
fn a_link_into_the_app_would_be_noticed() {
    assert_noticed(
        (
            "src/features/account/adapters/better-auth-accounts.ts",
            "      linksOpenTheWebApp,\n",
            "",
        ),
        COMPOSITION,
        "links in mails lead to the web app",
    );
}

/// Scenario: typescript-mobile: Sign-in stays in the app
#[test]
#[ignore = "needs an installed project"]
fn a_sign_in_that_opens_a_browser_would_be_noticed() {
    assert_noticed(
        (
            "src/features/account/adapters/better-auth-accounts.ts",
            r"/\/sign-up\/email$/",
            r"/\/sign-(in|up)\/email$/",
        ),
        COMPOSITION,
        "signing in opens no browser",
    );
}

/// Scenario: typescript-mobile: Domain that knows the phone
#[test]
#[ignore = "needs an installed project"]
fn the_domain_of_an_app_knows_no_library_and_no_other_layer() {
    for target in [
        "react-native",
        "@tanstack/react-query",
        "../application/projects.ts",
        "../../../components/button.tsx",
    ] {
        let rule = "app-domain-stands-alone";
        assert_borders(&[("features/projects/domain/broken.ts", target, rule)]);
    }
}

/// Scenario: typescript-mobile: Adapter used past its port
#[test]
#[ignore = "needs an installed project"]
fn only_the_composition_knows_an_adapter() {
    let adapter = "../adapters/better-auth-accounts.ts";
    assert_borders(&[
        (
            "features/account/application/broken.ts",
            adapter,
            "app-application-knows-no-adapter",
        ),
        (
            "features/account/application/broken.ts",
            "react-native",
            "app-application-knows-no-adapter",
        ),
        (
            "features/account/ui/broken.ts",
            adapter,
            "adapters-only-in-the-composition",
        ),
        (
            "app/broken.ts",
            "../platform/session-store.ts",
            "adapters-only-in-the-composition",
        ),
        (
            "components/broken.ts",
            "../platform/send.ts",
            "adapters-only-in-the-composition",
        ),
    ]);
}

/// Scenario: typescript-mobile: Password after signing in
#[test]
#[ignore = "needs an installed project"]
fn a_password_that_stays_in_memory_would_be_noticed() {
    assert_noticed(
        (
            "src/lib/query-client.ts",
            "mutations: { gcTime: 0 },",
            "mutations: {},",
        ),
        "src/lib/query-client.test.ts",
        "what was sent is forgotten",
    );
}

/// Scenario: typescript-mobile: Mobile app that reaches into the service
#[test]
#[ignore = "needs an installed project"]
fn the_mobile_app_knows_the_service_by_its_contract() {
    assert_borders(&[
        (
            "platform/broken.ts",
            "../../../../libs/core/ts/database/src/index.ts",
            "apps-use-contracts",
        ),
        (
            "platform/broken.ts",
            "../../../../services/api/modules/projects/src/index.ts",
            "apps-use-contracts",
        ),
    ]);
}

/// Scenario: typescript-mobile: Flow for another app
#[test]
#[ignore = "needs an installed project"]
fn a_flow_that_opens_another_app_would_be_noticed() {
    assert_noticed(
        (
            "app.json",
            "\"bundleIdentifier\": \"com.example.",
            "\"bundleIdentifier\": \"com.shop.",
        ),
        FLOW,
        "the flow opens this app",
    );
}

/// Scenario: typescript-mobile: Fields the flow types into
#[test]
#[ignore = "needs an installed project"]
fn a_field_the_flow_cannot_find_would_be_noticed() {
    assert_noticed(
        (
            "src/features/tasks/ui/new-task-form.tsx",
            "AppField name=\"title\"",
            "AppField name=\"text\"",
        ),
        FLOW,
        "the flow types into fields that a form has",
    );
    assert_noticed(
        ("src/components/form.tsx", "testID={field.name}", ""),
        SCREENS,
        "from the sign-up there is a way back",
    );
}

#[test]
#[ignore = "needs an installed project"]
fn the_tests_know_nothing_of_the_address_for_a_phone() {
    let ran = Command::new("bun")
        .args(["run", "test", COMPOSITION])
        .current_dir(Broken::new(PROJECT).project.join(APP))
        .env("EXPO_PUBLIC_API_ORIGIN", "http://192.168.0.7:3000")
        .status();
    assert!(ran.expect("bun runs").success());
}

/// Scenario: typescript-mobile: Fresh project with a mobile app
#[test]
#[ignore = "needs an installed project"]
fn the_check_makes_the_code_for_both_systems() {
    let project = &Broken::new(PROJECT).project;
    let ran = Command::new("bun")
        .args(["run", "check"])
        .current_dir(project)
        .status();
    assert!(ran.expect("bun runs").success());
    let made = fs::read_to_string(project.join(APP).join("dist/metadata.json")).expect("made");
    for system in ["android", "ios"] {
        assert!(
            made.contains(&format!("_expo/static/js/{system}/")),
            "{made}"
        );
    }
    let react = |package: &str| {
        let manifest = format!("{APP}/node_modules/{package}/package.json");
        let text = fs::read_to_string(project.join(manifest)).expect("installed");
        let manifest: serde_json::Value = serde_json::from_str(&text).expect("a manifest");
        manifest["version"].clone()
    };
    assert_eq!(react("react"), react("react-dom"));
}
