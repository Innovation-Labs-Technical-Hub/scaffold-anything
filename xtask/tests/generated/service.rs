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
