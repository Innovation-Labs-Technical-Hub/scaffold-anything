//! Answers become modules, and modules become one tree.

mod support;

use support::{answers, edit, engine, fixture_engine, fixture_sources, has, text};

fn selected(list: &[(&str, &[&str])]) -> Vec<String> {
    let engine = fixture_engine();
    let answered = engine
        .questions()
        .resolve(&support::choices(list))
        .expect("the answers fit");
    engine
        .select(&answered)
        .expect("no conflict")
        .iter()
        .map(|placed| match placed.service {
            Some(service) => format!("{}@{service}", placed.module.id()),
            None => placed.module.id().to_owned(),
        })
        .collect()
}

/// Scenario: composition: Required module added
#[test]
fn a_required_module_comes_with_the_one_that_needs_it() {
    let modules = selected(&[("platforms", &["web"])]);
    assert_eq!(
        modules,
        [
            "base",
            "license.mit",
            "ecosystem.ts",
            "platform.web",
            "library.kernel",
            "stack.web.gamma"
        ]
    );
}

/// Scenario: composition: Order independent of input order
#[test]
fn the_order_of_the_answers_does_not_change_the_order_of_modules() {
    let one: &[(&str, &[&str])] = &[
        ("services", &["worker", "api"]),
        ("service.api.language", &["go"]),
        ("infrastructure.services", &["cache", "database"]),
        ("platforms", &["web", "backend"]),
    ];
    let mut other = one.to_vec();
    other.reverse();
    let expected = selected(one);
    assert_eq!(expected, selected(&other));
    assert_eq!(
        expected,
        selected(&[
            ("platforms", &["backend", "web"]),
            ("infrastructure.services", &["database", "cache"]),
            ("service.api.language", &["go"]),
            ("services", &["api", "worker"]),
        ])
    );
    assert_eq!(
        expected[6..],
        [
            "stack.service.alpha@worker",
            "stack.service.beta@api",
            "stack.web.gamma",
            "infra.cache",
            "infra.database"
        ]
    );
}

/// Scenario: composition: Conflicting modules refused
#[test]
fn modules_that_refuse_each_other_are_both_named() {
    let mut sources = fixture_sources();
    edit(&mut sources, "modules/base/module.toml", |text| {
        format!("{text}\n[conflicts]\nmodules = [\"platform.web\"]\n")
    });
    let error = engine(&sources)
        .generate(&answers(&[]))
        .expect_err("base refuses the web platform");
    assert_eq!(
        error.to_string(),
        "`base` and `platform.web` cannot be in one project"
    );
}

/// Scenario: composition: Two services from one module
#[test]
fn one_module_is_placed_once_for_every_service() {
    let tree = fixture_engine()
        .generate(&answers(&[("services", &["public-api", "worker"])]))
        .expect("composes");
    assert!(text(&tree, "services/public-api/src/public_api.ts").contains("class PublicApiApp"));
    assert!(text(&tree, "services/worker/src/worker.ts").contains("\"@order-desk/worker\""));
    let compose = text(&tree, "compose.yaml");
    assert!(compose.contains("  - infra/docker/compose/public-api.yaml\n"));
    assert!(compose.contains("  - infra/docker/compose/worker.yaml\n"));
}

/// Scenario: composition: Format without a merger
#[test]
fn two_parts_of_a_file_without_a_merger_are_refused_with_both_modules() {
    let mut sources = fixture_sources();
    for module in ["infra/database", "infra/cache"] {
        edit(
            &mut sources,
            &format!("modules/{module}/module.toml"),
            |text| {
                format!(
                    "{text}\n[[contribute]]\nfile = \"values.yaml\"\nformat = \"yaml\"\nfragment = \"contrib/values.yaml\"\n"
                )
            },
        );
        edit(
            &mut sources,
            &format!("modules/{module}/contrib/values.yaml"),
            |_| "a: 1\n".to_owned(),
        );
    }
    let engine = engine(&sources);
    engine
        .generate(&answers(&[]))
        .expect("one part alone needs no merger");
    let both = answers(&[("infrastructure.services", &["database", "cache"])]);
    assert_eq!(
        engine.generate(&both).expect_err("no merger").to_string(),
        "`values.yaml` is written by `infra.cache` and `infra.database`, and `yaml` files cannot be merged"
    );
}

/// Scenario: composition: Conflicting scalar values
#[test]
fn a_key_set_to_two_values_is_refused_with_key_and_modules() {
    let mut sources = fixture_sources();
    edit(
        &mut sources,
        "modules/stack/web/gamma/contrib/package.json",
        |_| "{ \"private\": false }\n".to_owned(),
    );
    assert_eq!(
        engine(&sources)
            .generate(&answers(&[]))
            .expect_err("two values")
            .to_string(),
        "`package.json`: `private` is set differently by `ecosystem.ts` and `stack.web.gamma`"
    );
}

/// Scenario: composition: Two modules write one file
#[test]
fn a_file_written_by_two_modules_is_refused_with_path_and_modules() {
    let mut sources = fixture_sources();
    edit(&mut sources, "modules/platform/web/files/run.sh", |_| {
        String::new()
    });
    assert_eq!(
        engine(&sources)
            .generate(&answers(&[]))
            .expect_err("two owners")
            .to_string(),
        "`run.sh` is written by both `base` and `platform.web` and is not declared as shared"
    );
}

#[test]
fn a_leftover_of_the_sample_names_module_file_and_line() {
    let mut sources = fixture_sources();
    edit(&mut sources, "modules/base/files/run.sh", |_| {
        "#!/bin/sh\necho Scaffold-Sample\n".to_owned()
    });
    assert_eq!(
        engine(&sources)
            .generate(&answers(&[]))
            .expect_err("leftover")
            .to_string(),
        "`base` leaves the sample identity in the project:\n  run.sh:2: `scaffold-sample`"
    );
}

#[test]
fn a_path_that_becomes_unportable_through_a_name_is_refused() {
    let mut sources = fixture_sources();
    edit(&mut sources, "modules/base/files/docs/aux/notes.md", |_| {
        String::new()
    });
    assert_eq!(
        engine(&sources)
            .generate(&answers(&[]))
            .expect_err("reserved on Windows")
            .to_string(),
        "`base`: `docs/aux/notes.md` is not a portable path: Windows reserves this name"
    );
}

#[test]
fn programs_stay_executable_and_other_files_do_not() {
    let tree = fixture_engine().generate(&answers(&[])).expect("composes");
    let executable: Vec<&str> = tree
        .iter()
        .filter(|(_, file)| file.executable)
        .map(|(path, _)| path.as_str())
        .collect();
    assert_eq!(executable, ["run.sh"]);
}

/// Scenario: generated-baseline: Back end only
#[test]
fn a_back_end_alone_has_services_and_no_apps() {
    let tree = fixture_engine()
        .generate(&answers(&[("platforms", &["backend"])]))
        .expect("composes");
    assert!(has(&tree, "services"));
    assert!(!has(&tree, "apps"));
}

/// Scenario: generated-baseline: Library of a single ecosystem
#[test]
fn a_library_sits_under_its_ecosystem_also_when_there_is_only_one() {
    let tree = fixture_engine()
        .generate(&answers(&[("platforms", &["web"])]))
        .expect("composes");
    assert!(has(&tree, "libs/core/ts/kernel/src/index.ts"));
    assert!(!has(&tree, "libs/core/kernel"));
}

/// Scenario: generated-baseline: Service README
#[test]
fn a_service_has_a_readme_that_names_its_commands() {
    let tree = fixture_engine().generate(&answers(&[])).expect("composes");
    let readme = text(&tree, "services/api/README.md");
    assert!(readme.starts_with("# Api\n"));
    assert!(readme.contains("`node src/api.ts`") && readme.contains("`node --test`"));
}

/// Scenario: generated-baseline: Principles from modules
#[test]
fn the_principles_of_every_chosen_module_are_in_the_project() {
    let tree = fixture_engine()
        .generate(&answers(&[("platforms", &["backend"])]))
        .expect("composes");
    assert!(text(&tree, ".principles/working-here.md").contains("**Checked by.**"));
    assert!(text(&tree, ".principles/backend.md").contains("**Checked by.**"));
    assert!(!has(&tree, ".principles/web.md"));
}

/// Scenario: generated-baseline: Compose includes
#[test]
fn the_root_compose_file_includes_one_file_per_module() {
    let tree = fixture_engine().generate(&answers(&[])).expect("composes");
    assert_eq!(
        text(&tree, "compose.yaml"),
        "name: order-desk\n\ninclude:\n  - infra/docker/compose/api.yaml\n  - infra/docker/compose/database.yaml\n"
    );
    assert!(has(&tree, "infra/docker/compose/api.yaml"));
    assert!(has(&tree, "infra/docker/compose/database.yaml"));
}

/// Scenario: generated-baseline: Derived module selected
#[test]
fn the_notice_of_a_chosen_module_is_in_the_notices() {
    let baas = |observability| {
        fixture_engine()
            .generate(&answers(&[
                ("baas.use", &["yes"]),
                ("baas.provider", &["two"]),
                ("baas.observability", &[observability]),
            ]))
            .expect("composes")
    };
    assert!(!has(&baas("none"), "THIRD_PARTY_NOTICES.md"));
    let one = fixture_engine()
        .generate(&answers(&[("baas.use", &["yes"])]))
        .expect("composes");
    assert!(text(&one, "THIRD_PARTY_NOTICES.md").contains("## Observability settings"));
}

#[test]
fn the_record_of_the_answers_lists_every_choice_and_part() {
    let tree = fixture_engine()
        .generate(&answers(&[("services", &["api", "worker"])]))
        .expect("composes");
    let record = text(&tree, ".design/decisions/0001-starting-choices.md");
    assert!(record.contains("- **Which license:** MIT License. Short and permissive.\n"));
    assert!(record.contains("- **Which language (worker):** TypeScript."));
    assert!(record.contains("- **Names of the services:** `api`, `worker`\n"));
    assert_eq!(record.matches("- A TypeScript service.\n").count(), 1);
}

#[test]
fn the_same_answers_give_the_same_tree() {
    let one = fixture_engine().generate(&answers(&[])).expect("composes");
    let two = fixture_engine().generate(&answers(&[])).expect("composes");
    assert!(one.iter().eq(two.iter()));
}
