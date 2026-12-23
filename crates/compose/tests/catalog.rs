//! The catalog refuses what is not pinned, licensed and tested.

mod support;

use support::{edit, engine, fixture_sources, problems};

const MATRIX: &str = "catalog/matrix.toml";
const PACKAGE: &str = "modules/stack/web/gamma/contrib/package.json";

fn only(found: &[String]) -> &str {
    assert_eq!(found.len(), 1, "{found:#?}");
    &found[0]
}

/// Scenario: catalog: Floating version
#[test]
fn a_range_or_a_floating_tag_is_refused_with_module_file_and_dependency() {
    for version in ["^3.1.0", "latest", "3.x"] {
        let mut sources = fixture_sources();
        edit(&mut sources, PACKAGE, |text| text.replace("3.1.0", version));
        assert_eq!(
            only(&problems(&sources)),
            format!(
                "modules/stack/web/gamma/contrib/package.json: `stack.web.gamma` uses `npm:gamma-framework` at `{version}`, which is not an exact version"
            )
        );
    }
}

/// Scenario: catalog: Version differs from catalog
#[test]
fn another_version_than_the_catalogs_is_refused_with_both_versions() {
    let mut sources = fixture_sources();
    edit(&mut sources, PACKAGE, |text| text.replace("3.1.0", "3.2.0"));
    let found = problems(&sources);
    assert!(only(&found).contains("3.2.0, but the catalog pins 3.1.0"));
}

/// Scenario: catalog: Version for one module
#[test]
fn a_version_for_one_module_holds_for_nobody_else() {
    let pin = |module: &str, reason: &str| {
        let mut sources = fixture_sources();
        edit(&mut sources, "catalog/versions.toml", |text| {
            format!(
                "{text}\n[[version]]\nid = \"npm:gamma-framework\"\nversion = \"2.0.0\"\nlicense = \"MIT\"\nonly_for = \"{module}\"\n{reason}"
            )
        });
        sources
    };
    let reason = "reason = \"Its renderer needs it.\"\n";
    let own = pin("stack.web.gamma", reason);
    assert!(only(&problems(&own)).contains("3.1.0, but the catalog pins 2.0.0"));
    let mut changed = own;
    edit(&mut changed, PACKAGE, |text| text.replace("3.1.0", "2.0.0"));
    assert_eq!(problems(&changed), Vec::<String>::new());

    // Every other module keeps the version for all.
    assert_eq!(problems(&pin("base", reason)), Vec::<String>::new());
    assert!(only(&problems(&pin("base", ""))).contains("`only_for` and `reason` go together"));
    assert!(only(&problems(&pin("nobody", reason))).contains("`nobody`, which does not exist"));
}

/// Scenario: catalog: Option held back
#[test]
fn a_combination_with_an_option_held_back_is_created_by_the_checks() {
    let held_back = |reason: &str| {
        let mut sources = fixture_sources();
        edit(&mut sources, "catalog/options.toml", |text| {
            let value = "value = \"queue\"\n";
            text.replace(value, &format!("{value}held_back = \"{reason}\"\n"))
        });
        sources
    };
    assert_eq!(
        only(&problems(&held_back(" "))),
        "catalog/options.toml: `backend.jobs=queue` is held back without a reason"
    );
    let engine = engine(&held_back("Not proven.")).with_held_back();
    let combinations = engine.combinations().expect("readable");
    let (_, jobs) = combinations
        .iter()
        .find(|(id, _)| id == "jobs")
        .expect("it is tested");
    assert!(engine.sample(jobs).is_ok());
}

/// Scenario: catalog: Version file the check cannot read
#[test]
fn a_dependency_manifest_without_a_reader_is_refused() {
    let mut sources = fixture_sources();
    edit(
        &mut sources,
        "modules/stack/service/beta/files/pyproject.toml",
        |_| "[project]\n".to_owned(),
    );
    assert!(
        only(&problems(&sources))
            .starts_with("modules/stack/service/beta/files/pyproject.toml: declares versions")
    );
}

/// Scenario: catalog: Tool that a workflow downloads
#[test]
fn the_version_of_a_tool_in_a_workflow_is_compared_with_its_pin() {
    let mut sources = fixture_sources();
    let workflow = "modules/stack/web/gamma/project/.github/workflows/gamma.yml";
    edit(&mut sources, workflow, |_| {
        "env:\n  NODE_VERSION: 24.23.0\n".to_owned()
    });
    assert_eq!(problems(&sources), Vec::<String>::new());
    edit(&mut sources, workflow, |text| {
        text.replace("24.23.0", "24.1.0")
    });
    assert!(only(&problems(&sources)).contains("24.1.0, but the catalog pins 24.23.0"));
}

/// Scenario: catalog: Go module without a sum
#[test]
fn a_go_module_with_a_missing_sum_is_refused() {
    let directory = "modules/stack/service/beta/files";
    let mut sources = fixture_sources();
    edit(&mut sources, &format!("{directory}/go.mod"), |_| {
        "module example.com/x\n\nrequire example.com/y v1.0.0 // indirect\n".to_owned()
    });
    let missing = "has no sum for `example.com/y`";
    assert!(only(&problems(&sources)).contains(missing));
    let sums = format!("{directory}/go.sum");
    edit(&mut sources, &sums, |_| {
        "example.com/y v0.9.0 h1:a=\n".to_owned()
    });
    assert!(only(&problems(&sources)).contains(missing));
    edit(&mut sources, &sums, |_| {
        "example.com/y v1.0.0 h1:a=\n".to_owned()
    });
    assert_eq!(problems(&sources), Vec::<String>::new());
}

/// Scenario: catalog: Lock file out of step
#[test]
fn a_lock_file_with_another_version_is_refused() {
    let mut sources = fixture_sources();
    let manifest = r#"{"devDependencies":{"gamma-framework":"3.1.0"}}"#;
    let lock = r#"{"packages":{"":{"devDependencies":{"gamma-framework":"3.1.0"}},"node_modules/gamma-framework":{"version":"3.0.0"}}}"#;
    let directory = "modules/base/files/tools";
    edit(&mut sources, &format!("{directory}/package.json"), |_| {
        manifest.to_owned()
    });
    assert!(only(&problems(&sources)).contains("without its lock file"));
    let lock_path = format!("{directory}/package-lock.json");
    edit(&mut sources, &lock_path, |_| lock.to_owned());
    let found = problems(&sources);
    assert!(only(&found).contains("`base` has `gamma-framework` at another version"));
    edit(&mut sources, &lock_path, |_| lock.replace("3.0.0", "3.1.0"));
    assert_eq!(problems(&sources), Vec::<String>::new());
}

/// Scenario: catalog: Disallowed license
#[test]
fn a_license_outside_the_list_needs_an_exception_with_a_reason() {
    let mut sources = fixture_sources();
    edit(&mut sources, "catalog/versions.toml", |text| {
        text.replace(
            "exception = \"Runs as a separate, unmodified service.\"\n",
            "",
        )
    });
    assert_eq!(
        only(&problems(&sources)),
        "catalog/versions.toml: `image:database` has the license `Database-License`, which is not allowed and has no exception"
    );
}

/// Scenario: catalog: Option without a combination
#[test]
fn an_option_no_combination_holds_is_refused_with_its_module() {
    let mut sources = fixture_sources();
    edit(&mut sources, MATRIX, |text| {
        text.replace("baas.payments = \"cards\"\n", "")
    });
    assert_eq!(
        only(&problems(&sources)),
        "catalog/matrix.toml: no combination holds `baas.payments=cards`, so its module `feature.payments` is not tested"
    );
}

/// Scenario: catalog: Interacting pair without a combination
#[test]
fn a_pair_that_can_affect_each_other_needs_a_combination() {
    let mut sources = fixture_sources();
    edit(&mut sources, "modules/infra/cache/module.toml", |text| {
        format!("{text}\n[interaction]\ninteracts_with = [\"feature.queue\"]\n")
    });
    assert_eq!(
        only(&problems(&sources)),
        "catalog/matrix.toml: `backend.jobs=queue` and `infrastructure.services=cache` can affect each other and no combination holds both"
    );
}

/// Scenario: catalog: Defaults without a combination
#[test]
fn the_defaults_need_a_combination_of_their_own() {
    let mut sources = fixture_sources();
    edit(&mut sources, MATRIX, |text| {
        text.replacen(
            "id = \"defaults\"\n",
            "id = \"defaults\"\n[combination.answers]\nproject.license = \"apache-2.0\"\n",
            1,
        )
        .replacen("project.license = \"apache-2.0\"\nservice", "service", 1)
    });
    assert_eq!(
        only(&problems(&sources)),
        "catalog/matrix.toml: no combination is exactly the default of every question"
    );
}

/// Scenario: question-flow: Missing message id
#[test]
fn a_text_id_the_messages_do_not_have_is_refused() {
    let mut sources = fixture_sources();
    edit(&mut sources, "catalog/messages/en.toml", |text| {
        text.replace("gamma = \"A web app.\"\n", "")
    });
    assert_eq!(
        only(&problems(&sources)),
        "modules/stack/web/gamma/module.toml: the text `module.gamma` is not in catalog/messages/en.toml"
    );
}
