//! The borders of the web app, and what its tests notice.

use crate::broken::assert_noticed_by_web;
use crate::workspace::assert_border;

fn assert_borders(cases: &[(&str, &str, &str)]) {
    for (file, target, rule) in cases {
        let import = format!("import * as x from '{target}';\nexport {{ x }};");
        assert_border(&format!("apps/web/src/{file}"), &import, rule);
    }
}

/// Scenario: typescript-web: App that reaches into the service
#[test]
#[ignore = "needs an installed project"]
fn the_app_reaches_no_database_and_nothing_inside_the_service() {
    assert_borders(&[
        (
            "lib/broken.ts",
            "../../../../libs/core/ts/database/src/index.ts",
            "apps-use-contracts",
        ),
        (
            "lib/broken.ts",
            "../../../../services/api/modules/projects/src/index.ts",
            "apps-use-contracts",
        ),
        (
            "lib/broken.ts",
            "../../../../services/api/src/config.ts",
            "apps-use-contracts",
        ),
        ("lib/broken.ts", "@repo/database", "only-what-exists"),
        ("lib/broken.ts", "drizzle-orm", "only-what-exists"),
    ]);
}

/// Scenario: typescript-web: Feature that reaches into another one
#[test]
#[ignore = "needs an installed project"]
fn features_meet_in_pages_only_and_through_their_entry() {
    assert_borders(&[
        (
            "features/tasks/broken.ts",
            "../projects/index.ts",
            "features-stay-apart",
        ),
        (
            "features/tasks/broken.ts",
            "../../routes/index.tsx",
            "features-stay-apart",
        ),
        (
            "routes/-broken.ts",
            "../features/tasks/tasks.ts",
            "feature-public-entry",
        ),
        (
            "lib/broken.ts",
            "../features/tasks/index.ts",
            "shared-code-knows-no-feature",
        ),
    ]);
}

/// Scenario: typescript-web: Address made up by a client
#[test]
#[ignore = "needs an installed project"]
fn an_address_that_a_client_made_up_would_be_noticed() {
    assert_noticed_by_web(
        "src/lib/forward.ts",
        "...['host', 'content-length', ADDRESS],",
        "...['host', 'content-length'],",
        "src/lib/forward.test.ts",
        "the address of the client is what the server saw",
    );
}

/// Scenario: typescript-web: Sign-in link that leads elsewhere
#[test]
#[ignore = "needs an installed project"]
fn a_way_to_another_website_would_be_noticed() {
    assert_noticed_by_web(
        "src/lib/own-page.ts",
        r"[^\s\\]*$/",
        r"[^\\]*$/",
        "src/lib/own-page.test.ts",
        "leads to another website, and is refused",
    );
}

/// Scenario: typescript-web: Dead link that leads to the start
#[test]
#[ignore = "needs an installed project"]
fn a_start_that_drops_why_a_link_failed_would_be_noticed() {
    assert_noticed_by_web(
        "src/routes/index.tsx",
        "if (search.error) throw redirect({ to: '/sign-in', search: { error: search.error } });",
        "",
        "src/router.test.tsx",
        "a dead link that leads to the start says so",
    );
}
