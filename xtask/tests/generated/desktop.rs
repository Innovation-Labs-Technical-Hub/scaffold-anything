//! The borders of the desktop app, and what its tests notice.

#[cfg(unix)] // Used by the test of programs, which says why.
use std::fs;
use std::process::Command;

use crate::broken::Broken;
use crate::workspace::assert_border_in;

const PROJECT: &str = "desktop";
const APP: &str = "apps/desktop";

/// What the tests of the shell say, which have to fail.
fn refused_by_go(broken: &Broken) -> String {
    let ran = Command::new("go")
        .args(["test", "-tags", "server", "./..."])
        .current_dir(broken.project.join(APP))
        .env("CGO_ENABLED", "0")
        .output()
        .expect("go runs");
    let output = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert!(!ran.status.success(), "the tests pass:\n{output}");
    output
}

/// Breaks one line of the shell and expects the named test to notice.
fn assert_noticed(file: &str, from: &str, to: &str, noticed_by: &str) {
    let broken = Broken::new(PROJECT).edit(&format!("{APP}/{file}"), from, to);
    let output = refused_by_go(&broken);
    let failed = format!("--- FAIL: {noticed_by} ");
    assert!(output.contains(&failed), "{noticed_by}:\n{output}");
}

/// Scenario: wails-desktop: Address of a screen
#[test]
#[ignore = "needs an installed project"]
fn a_page_in_place_of_a_missing_script_would_be_noticed() {
    assert_noticed(
        "internal/pages/pages.go",
        r#"path.Ext(request.URL.Path) != """#,
        r#"path.Ext(request.URL.Path) == "never""#,
        "TestEveryAddressOfAScreenGetsThePageThatStartsThem",
    );
}

/// Scenario: wails-desktop: Computer that calls a script something else
#[test]
#[ignore = "needs an installed project"]
fn a_type_from_the_system_would_be_noticed() {
    for (file, from, noticed_by) in [
        (
            "internal/pages/pages.go",
            r#"header.Set("Content-Type", types[path.Ext(request.URL.Path)])"#,
            "TestAFileHasItsTypeWhateverTheSystemSays",
        ),
        (
            "internal/pages/types.go",
            r#"".woff2": "font/woff2","#,
            "TestAPageGetsNothingFromWails",
        ),
    ] {
        assert_noticed(file, from, "", noticed_by);
    }
}

/// Scenario: wails-desktop: System that refuses the sandbox
#[test]
#[ignore = "needs an installed project"]
fn a_refused_sandbox_without_a_reason_would_be_noticed() {
    assert_noticed(
        "internal/sandbox/sandbox.go",
        "!errors.As(err, &refused)",
        "errors.As(err, &refused)",
        "TestASystemThatRefusesTheSandboxIsNamedBeforeTheWindowOpens",
    );
}

/// Scenario: wails-desktop: Profile for the program
#[test]
#[ignore = "needs an installed project"]
fn the_profile_names_one_program_and_allows_one_thing() {
    let project = &Broken::new(PROJECT).project;
    let ran = Command::new("bun")
        .args(["run", "sandbox", "/usr/bin/shop"])
        .current_dir(project.join(APP))
        .output()
        .expect("bun runs");
    let profile = String::from_utf8_lossy(&ran.stdout).into_owned();
    let (_, rules) = profile.split_once("\nprofile ").expect("a profile");
    let (head, rules) = rules.split_once(" {\n").expect("its rules");
    assert!(
        head.ends_with(r#" "/usr/bin/shop" flags=(unconfined)"#),
        "{head}"
    );
    let rules: Vec<_> = rules
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    assert!(
        matches!(rules[..], ["userns,", include, "}"] if include.starts_with("include if exists <local/")),
        "{profile}"
    );
}

/// Scenario: wails-desktop: Colors chosen in the window
#[test]
#[ignore = "needs an installed project"]
fn forgotten_colors_would_be_noticed() {
    let output = Broken::new(PROJECT)
        .edit(
            &format!("{APP}/src/cookies.ts"),
            "storage.setItem(PLACE, ",
            "String(",
        )
        .refused(APP, &["run", "test"]);
    assert!(output.contains("what a screen remembers"), "{output}");
    let output = Broken::new(PROJECT)
        .edit(
            "apps/web/src/features/appearance/appearance-provider.tsx",
            "store.setState({ mode: modeIn(document.cookie) })",
            "store.setState({ mode: initial })",
        )
        .refused("apps/web", &["run", "test", "appearance"]);
    assert!(output.contains("a page that was made ahead"), "{output}");
}

/// Scenario: wails-desktop: Start of another app
#[test]
#[ignore = "needs an installed project"]
fn screens_with_the_start_of_another_app_would_be_noticed() {
    let make = |broken: &Broken| {
        let ran = Command::new("bun")
            .args(["run", "build"])
            .current_dir(broken.project.join(APP))
            .output();
        assert!(ran.expect("bun runs").status.success());
    };
    let config = format!("{APP}/vite.config.ts");
    let broken = Broken::new(PROJECT).edit(&config, "/src/client.tsx'", "/src/gone.tsx'");
    make(&broken);
    let output = refused_by_go(&broken);
    drop(broken);
    // What was made from the broken file is not a source, so nobody else puts it back.
    make(&Broken::new(PROJECT));
    let noticed_by = "--- FAIL: TestTheScreensStartWithTheStartOfThisApp ";
    assert!(output.contains(noticed_by), "{output}");
}

/// Scenario: wails-desktop: Session hidden from the pages
#[test]
#[ignore = "needs an installed project"]
fn a_session_that_a_page_sees_would_be_noticed() {
    assert_noticed(
        "internal/session/session.go",
        r#"header.Del("Set-Cookie")"#,
        "",
        "TestARequestNamesTheAppAndNothingOfThePage",
    );
}

/// Scenario: wails-desktop: Signing out of the desktop app
#[test]
#[ignore = "needs an installed project"]
fn a_session_left_in_the_store_would_be_noticed() {
    assert_noticed(
        "internal/session/session.go",
        "err := s.store.Remove()",
        "err := error(nil)",
        "TestNothingIsLeftOfASessionThatEnds",
    );
}

/// Scenario: wails-desktop: System without a store
#[test]
#[ignore = "needs an installed project"]
fn a_store_that_fails_in_silence_would_be_noticed() {
    assert_noticed(
        "internal/session/session.go",
        r#"s.warn("the session is kept only until the app is closed", err)"#,
        "_ = err",
        "TestWithoutAStoreASessionLastsUntilTheAppIsClosed",
    );
}

/// Scenario: wails-desktop: Address without encryption
#[test]
#[ignore = "needs an installed project"]
fn an_address_without_encryption_would_be_noticed() {
    for noticed_by in [
        "TestAnyOtherAddressIsRefused",
        "TestAnAppForAnAddressWithoutEncryptionDoesNotStart",
    ] {
        assert_noticed(
            "internal/address/address.go",
            "!isThisComputer(read.Hostname())",
            "isThisComputer(read.Hostname())",
            noticed_by,
        );
    }
}

/// Scenario: wails-desktop: Request from the window
#[test]
#[ignore = "needs an installed project"]
fn a_request_that_tells_about_the_page_would_be_noticed() {
    for (from, to) in [
        (r#""Content-Type"} {"#, r#""Content-Type", "Origin"} {"#),
        ("{appOrigin: {origin}}", "{}"),
        ("kept.AddTo(request.Out.Header)", ""),
    ] {
        assert_noticed(
            "internal/pages/api.go",
            from,
            to,
            "TestARequestNamesTheAppAndNothingOfThePage",
        );
    }
}

/// Scenario: wails-desktop: Script that somebody brought in
#[test]
#[ignore = "needs an installed project"]
fn a_policy_that_lets_others_in_would_be_noticed() {
    for (from, to) in [
        (r#""default-src 'self'""#, r#""default-src *""#),
        (r#"{"'self'"}"#, r#"{"'self'", "'unsafe-inline'"}"#),
    ] {
        assert_noticed(
            "internal/pages/policy.go",
            from,
            to,
            "TestAPageRunsOnlyWhatBelongsToTheApp",
        );
    }
}

/// Scenario: wails-desktop: Page that calls the system
#[test]
#[ignore = "needs an installed project"]
fn a_page_that_reaches_wails_would_be_noticed() {
    assert_noticed(
        "main.go",
        "func(http.Handler) http.Handler { return answers }",
        "func(next http.Handler) http.Handler { return next }",
        "TestAPageGetsNothingFromWails",
    );
}

/// Scenario: wails-desktop: Website in the window
#[test]
#[ignore = "needs an installed project"]
fn a_website_that_uses_the_session_would_be_noticed() {
    for (from, to) in [
        ("len(origins) > 0", "len(origins) > 9"),
        (r#"&& kind == "application/json""#, r#"&& kind != """#),
        ("if !isFromTheApp(request) {", "if false {"),
    ] {
        assert_noticed(
            "internal/pages/sender.go",
            from,
            to,
            "TestAWebsiteInTheWindowChangesNothing",
        );
    }
}

/// Scenario: wails-desktop: Website that signs somebody in
#[test]
#[ignore = "needs an installed project"]
fn a_session_that_a_website_began_would_be_noticed() {
    assert_noticed(
        "internal/session/session.go",
        "if onlyReads && ",
        "if false && ",
        "TestAnAnswerThatWasOnlyReadBeginsNoSession",
    );
    assert_noticed(
        "internal/pages/api.go",
        "kept.TakeFrom(answer.Header, onlyReads(answer.Request))",
        "kept.TakeFrom(answer.Header, false)",
        "TestAWebsiteInTheWindowSignsNobodyIn",
    );
}

/// Scenario: wails-desktop: Website that shows the app
#[test]
#[ignore = "needs an installed project"]
fn an_app_in_the_frame_of_a_website_would_be_noticed() {
    assert_noticed(
        "internal/pages/policy.go",
        r#""frame-ancestors 'none'","#,
        "",
        "TestAPageRunsOnlyWhatBelongsToTheApp",
    );
    let output = Broken::new(PROJECT)
        .edit(
            &format!("{APP}/src/own-window.ts"),
            "self !== top",
            "self === null",
        )
        .refused(APP, &["run", "test"]);
    assert!(output.contains("start in a window and not"), "{output}");
}

/// Scenario: wails-desktop: Answer opened as a page
#[test]
#[ignore = "needs an installed project"]
fn an_answer_that_runs_as_a_page_would_be_noticed() {
    assert_noticed(
        "internal/pages/api.go",
        r#"answer.Header.Set("Content-Security-Policy", nothing)"#,
        "_ = nothing",
        "TestAnAnswerOpenedAsAPageDoesNothing",
    );
}

/// Scenario: wails-desktop: App that imports another app
#[test]
#[ignore = "needs an installed project"]
fn apps_stay_apart() {
    for (file, target) in [
        ("apps/desktop/src/broken.ts", "../../web/src/lib/explain.ts"),
        (
            "apps/web/src/lib/broken.ts",
            "../../../desktop/src/cookies.ts",
        ),
    ] {
        let import = format!("import * as x from '{target}';\nexport {{ x }};");
        assert_border_in(PROJECT, file, &import, "apps-stay-apart");
    }
}

/// Runs the command that tries a program, with a script in the place of one.
#[cfg(unix)] // Used by the test of programs, which says why.
fn tried(script: &str) -> (bool, String) {
    use std::os::unix::fs::PermissionsExt as _;

    let file = format!("{APP}/a-program");
    let broken = Broken::new(PROJECT).add(&file, &format!("#!/bin/sh\n{script}\n"));
    let executable = fs::Permissions::from_mode(0o755);
    fs::set_permissions(broken.project.join(&file), executable).expect("changed");
    let ran = Command::new("bun")
        .args(["run", "app:try", "a-program"])
        .current_dir(broken.project.join(APP))
        .output()
        .expect("bun runs");
    let output = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran.status.success(), output)
}

/// One test, because the command takes the port of the web app.
///
/// Scenario: wails-desktop: Program that opens
/// Scenario: wails-desktop: Program that does not open
#[cfg(unix)] // Windows: the stand-in for the program is a shell script, which it cannot start.
#[test]
#[ignore = "needs an installed project"]
fn a_program_works_when_its_screens_reach_the_service() {
    let app = Broken::new(PROJECT).project.join(APP).join("app.json");
    let app = fs::read_to_string(app).expect("a file of the project");
    let app: serde_json::Value = serde_json::from_str(&app).expect("a description");
    let name = app["origin"].as_str().expect("a name");
    let asks = |name: &str| {
        format!(
            "curl --silent --header 'Expo-Origin: {name}' http://localhost:3000/api/auth/get-session\nsleep 20"
        )
    };
    let (works, output) = tried(&asks(name));
    assert!(works, "{output}");
    let (works, output) = tried(&asks("other://"));
    assert!(
        !works && output.contains("it calls itself other://"),
        "{output}"
    );
    let (works, output) = tried("exit 3");
    assert!(!works && output.contains("it ended with 3"), "{output}");
}

/// Scenario: wails-desktop: Fresh project with a desktop app
#[test]
#[ignore = "needs an installed project"]
fn the_check_makes_the_screens_for_the_window() {
    let project = &Broken::new(PROJECT).project;
    let ran = Command::new("bun")
        .args(["run", "check"])
        .current_dir(project)
        .status();
    assert!(ran.expect("bun runs").success());
    assert!(
        project
            .join(APP)
            .join("dist/pages/client/_shell.html")
            .exists()
    );
}
