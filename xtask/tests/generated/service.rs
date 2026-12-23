//! What the tests of the back end notice.

use crate::broken::{Broken, assert_noticed};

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
        "if (origin !== null) return origin === webOrigin;",
        "if (origin !== null) return webOrigin !== '';",
        "src/app.test.ts",
        "another website cannot use the session",
    );
}

/// Scenario: typescript-service: Call that no route answers
#[test]
#[ignore = "needs an installed project"]
fn a_call_that_no_route_answers_would_be_noticed() {
    for (from, to) in [
        ("{ method: 'PATCH', body }", "{ method: 'POST', body }"),
        (
            "  list: (projectId: string, signal?: AbortSignal) => request(TaskList, ofProject(projectId), { signal }),\n",
            "",
        ),
    ] {
        assert_noticed(
            "services/api/contract/src/tasks.ts",
            from,
            to,
            "src/contract.test.ts",
            "the contract has a call for every route, and no other",
        );
    }
}

/// Scenario: typescript-service: App that is listed
#[test]
#[ignore = "needs an installed project"]
fn an_app_that_is_locked_out_would_be_noticed() {
    assert_noticed(
        "services/api/src/app.ts",
        "headers.set('origin', webOrigin);",
        "headers.delete('nothing');",
        "src/app.test.ts",
        "an app that the service knows is answered like the web app",
    );
}

/// Scenario: typescript-service: App that is not listed
/// Scenario: typescript-service: Website that poses as an app
#[test]
#[ignore = "needs an installed project"]
fn a_stranger_that_names_an_app_would_be_noticed() {
    for (from, to) in [
        (
            "return appOrigins.includes(headers.get(APP_ORIGIN_HEADER) ?? '');",
            "return appOrigins.length > 0;",
        ),
        (
            "if (origin !== null) return origin === webOrigin;",
            "if (origin === webOrigin) return true;",
        ),
    ] {
        assert_noticed(
            "services/api/src/app.ts",
            from,
            to,
            "src/app.test.ts",
            "nobody else gets in by naming an app",
        );
    }
    assert_noticed(
        "services/api/src/app.ts",
        "app.use(secureHeaders());",
        "app.use(async (c, next) => {\n    await next();\n    c.header('access-control-allow-origin', '*');\n  });",
        "src/app.test.ts",
        "a browser is never told that another website may ask",
    );
}

/// Scenario: typescript-service: Website in the list of apps
#[test]
#[ignore = "needs an installed project"]
fn a_website_in_the_list_of_apps_would_be_noticed() {
    assert_noticed(
        "services/api/src/config.ts",
        "(?!(https?|wss?|file|data|blob|javascript|about):)",
        "",
        "src/config.test.ts",
        "apps are named by their schemes, and a website is not an app",
    );
}

/// Scenario: typescript-service: Link that leads into an app
#[test]
#[ignore = "needs an installed project"]
fn a_link_that_takes_the_session_into_an_app_would_be_noticed() {
    assert_noticed(
        "services/api/src/identity/identity.ts",
        "trustedOrigins: [webOrigin],",
        "trustedOrigins: [webOrigin, 'order-desk://'],",
        "src/app.test.ts",
        "no link in a mail leads into an app",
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
        "src/sample.test.ts",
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

/// Breaks one line of the database library and expects the named test to notice.
fn assert_noticed_by_library(file: &str, from: &str, to: &str, noticed_by: &str) {
    let path = format!("libs/core/ts/database/src/{file}");
    let broken = Broken::new("defaults").edit(&path, from, to);
    let output = broken.refused("libs/core/ts/database", &["run", "test"]);
    assert!(output.contains(noticed_by), "{noticed_by}:\n{output}");
}

/// Scenario: typescript-service: SQL of a module
#[test]
#[ignore = "needs an installed project"]
fn sql_that_a_module_brings_would_be_noticed() {
    let changed = "an expression cannot be changed, and one from elsewhere is refused";
    for (from, to) in [
        (
            "expression === undefined || made.has(expression)",
            "expression === undefined || expression",
        ),
        ("  freeze(expression);\n", ""),
    ] {
        assert_noticed_by_library("expressions.ts", from, to, changed);
    }
    assert_noticed_by_library(
        "expressions.ts",
        "  if ('getSQL' in value) throw refusal();\n",
        "",
        "what looks like SQL is a value among others",
    );
}

/// Scenario: typescript-service: Table of somebody else
#[test]
#[ignore = "needs an installed project"]
fn a_table_declared_by_somebody_else_would_be_noticed() {
    assert_noticed_by_library(
        "door.ts",
        "if (listed.has(table)) return table;",
        "if (listed) return table;",
        "a table the service does not list is refused",
    );
}

/// Scenario: typescript-service: Older link
#[test]
#[ignore = "needs an installed project"]
fn a_link_that_outlives_a_new_password_would_be_noticed() {
    assert_noticed(
        "services/api/src/identity/identity.ts",
        "onPasswordReset: ({ user }) => forgetResetLinks(connection, user.id),",
        "onPasswordReset: async () => void forgetResetLinks,",
        "src/app.test.ts",
        "a new password ends the sessions of the old one, and the other links",
    );
}

/// Scenario: typescript-service: Password changed while signed in
#[test]
#[ignore = "needs an installed project"]
fn a_session_that_outlives_a_new_password_would_be_noticed() {
    assert_noticed(
        "services/api/src/identity/account-rules.ts",
        "revokeOtherSessions: true",
        "revokeOtherSessions: false",
        "src/app.test.ts",
        "a password changed while signed in ends the other sessions",
    );
}

/// Scenario: typescript-service: Sign-up that is not valid
#[test]
#[ignore = "needs an installed project"]
fn an_answer_that_tells_who_has_an_account_would_be_noticed() {
    for (from, to) in [
        ("if (hasZeroByte(ctx.body))", "if (!hasZeroByte)"),
        ("if (!success)", "if (!NewAccount)"),
    ] {
        assert_noticed(
            "services/api/src/identity/account-rules.ts",
            from,
            to,
            "src/app.test.ts",
            "the service checks the name of an account, and tells nothing about the address",
        );
    }
}
