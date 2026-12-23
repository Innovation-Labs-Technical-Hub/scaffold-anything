//! The two walls between tenants, each without the other one.

use crate::broken::{Broken, assert_noticed_in};

const TENANTS: &str = "tenants";
const LIBRARY: &str = "libs/core/ts/database/src/scope.ts";
const MIGRATION: &str = "services/api/migrations/0000_start.sql";
const ACCESS: &str = "services/api/src/identity/access.ts";
const SUITE: &str = "src/isolation.test.ts";
const FIRST_WALL: &str = "the first wall holds alone";
const SECOND_WALL: &str = "the second wall holds alone";

/// The tests of the suite that fail, one line each.
fn failures(output: &str) -> Vec<&str> {
    output
        .lines()
        .filter(|line| line.contains("FAIL"))
        .collect()
}

/// Checks that the suite fails for every table at one wall, and at no other.
fn assert_only(output: &str, wall: &str) {
    let failed = failures(output);
    for table in ["projects", "tasks"] {
        let named = |line: &&str| line.contains(table) && line.contains(wall);
        assert!(failed.iter().any(named), "{table}: {wall}:\n{output}");
    }
    assert!(failed.iter().all(|line| line.contains(wall)), "{output}");
}

/// Scenario: typescript-tenancy: Filter missing in the library
#[test]
#[ignore = "needs an installed project"]
fn without_the_filter_the_database_still_refuses() {
    let broken = Broken::new(TENANTS).edit(
        LIBRARY,
        "and(eq(tenantOf(table), tenantId), where)",
        "tenantOf(table) && tenantId ? where : where",
    );
    assert_only(&broken.refused_by_test(SUITE), FIRST_WALL);
}

/// Scenario: typescript-tenancy: Policy missing in the database
#[test]
#[ignore = "needs an installed project"]
fn without_the_policies_the_library_still_filters_and_no_migration_passes() {
    let open = |broken: Broken, table: &str| {
        let policy = format!(
            "CREATE POLICY \"{table}_tenant\" ON \"{table}\" AS PERMISSIVE FOR ALL TO public USING ("
        );
        broken.edit(MIGRATION, &policy, &format!("{policy}true or "))
    };
    let broken = open(open(Broken::new(TENANTS), "projects"), "tasks");
    assert_only(&broken.refused_by_test(SUITE), SECOND_WALL);
    drop(broken);

    let none = "CREATE POLICY \"tasks_tenant\"";
    let broken = Broken::new(TENANTS).edit(MIGRATION, none, &format!("-- {none}"));
    let output = broken.refused_by_test(SUITE);
    assert!(
        output.contains("the table tasks has tenants and no policy"),
        "{output}"
    );
}

/// Scenario: typescript-tenancy: Session in a workspace left behind
#[test]
#[ignore = "needs an installed project"]
fn a_membership_that_is_not_read_again_would_be_noticed() {
    assert_noticed_in(
        TENANTS,
        (
            ACCESS,
            "return found;",
            "return found ?? { tenantId: activeOrganizationId };",
        ),
        "src/workspaces.test.ts",
        "who is removed from a workspace is out at once",
    );
}

/// Scenario: typescript-tenancy: Workspace of somebody else
#[test]
#[ignore = "needs an installed project"]
fn a_tenant_that_follows_the_user_would_be_noticed() {
    assert_noticed_in(
        TENANTS,
        (
            ACCESS,
            "return found;",
            "return found && { tenantId: userId };",
        ),
        "src/sample-workspaces.test.ts",
        "data stays in the workspace it was made in",
    );
}

/// Scenario: typescript-tenancy: First sign-in
#[test]
#[ignore = "needs an installed project"]
fn a_sign_in_without_a_workspace_would_be_noticed() {
    assert_noticed_in(
        TENANTS,
        (
            ACCESS,
            "if (known) return known.id;",
            "if (known || userId) return known?.id ?? '';",
        ),
        "src/workspaces.test.ts",
        "everybody starts in a workspace of their own",
    );
}

/// Scenario: typescript-tenancy: Founder who was removed
#[test]
#[ignore = "needs an installed project"]
fn a_founder_who_comes_back_would_be_noticed() {
    assert_noticed_in(
        TENANTS,
        (ACCESS, "if (made.length > 0) {", "if (made.length >= 0) {"),
        "src/workspaces.test.ts",
        "a founder who was removed does not come back with the next sign-in",
    );
}
