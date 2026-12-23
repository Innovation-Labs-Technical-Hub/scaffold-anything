//! Lock files of a workspace that several modules add to.

mod support;

use scaffold_catalog::{Catalog, QuestionKind};
use scaffold_compose::Engine;
use support::{answers, edit, engine, fixture_engine, fixture_sources, has, problems, text};

const STORED: &str = "catalog/locks/defaults/bun.lock";

fn missing(engine: &Engine, project: &scaffold_tree::Tree) -> Vec<String> {
    engine.missing_lock_files(|path| project.has(path))
}

/// Scenario: catalog: Exact combination
#[test]
fn a_tested_combination_gets_its_lock_file_with_the_names_of_the_project() {
    let engine = fixture_engine();
    // The license changes no dependency.
    for given in [
        &[][..],
        &[
            ("project.license", &["apache-2.0"][..]),
            ("baas.use", &["no"]),
        ],
    ] {
        let project = engine.generate(&answers(given)).expect("composes");
        assert!(text(&project, "bun.lock").contains("\"name\": \"order-desk\""));
        assert_eq!(missing(&engine, &project), [""; 0]);
        assert!(!text(&project, "README.md").contains("Lock file"));
    }
}

#[test]
fn answers_without_a_stored_lock_file_get_a_readme_that_says_what_to_do() {
    let engine = fixture_engine();
    let given = [("platforms", &["backend"][..])];
    let project = engine.generate(&answers(&given)).expect("composes");
    assert!(!has(&project, "bun.lock"));
    assert_eq!(missing(&engine, &project), ["bun.lock"]);
    let readme = text(&project, "README.md");
    assert!(readme.contains("## Lock file"), "{readme}");
    assert!(readme.contains("commit `bun.lock`"), "{readme}");
}

/// Scenario: catalog: Tested combination without its lock file
#[test]
fn a_tested_combination_needs_a_lock_file_that_fits() {
    let shown = |sources: &[scaffold_manifest::SourceFile]| -> Vec<String> {
        let found = engine(sources).lock_problems().expect("composes");
        found.iter().map(ToString::to_string).collect()
    };
    let mut sources = fixture_sources();
    assert_eq!(shown(&sources), [""; 0]);

    edit(&mut sources, STORED, |text| text.replace("3.1.0", "3.0.0"));
    let found = shown(&sources);
    assert_eq!(
        found[0],
        "catalog/locks/defaults/bun.lock: does not fit its combination: the root asks for another `gamma-framework`"
    );
    assert!(
        found.iter().any(|problem| problem
            == "catalog/locks: the combination `jobs` has no lock file that fits it"),
        "{found:#?}"
    );

    sources.retain(|file| file.path != STORED);
    assert!(shown(&sources)[0].contains("the combination `defaults` has no lock file"));
}

#[test]
fn a_lock_file_that_belongs_to_nothing_is_refused() {
    let mut sources = fixture_sources();
    edit(&mut sources, "catalog/locks/unknown/bun.lock", |_| {
        "{}".to_owned()
    });
    edit(&mut sources, "catalog/locks/jobs/yarn.lock", |_| {
        "{}".to_owned()
    });
    let found = problems(&sources);
    assert_eq!(
        found,
        [
            "catalog/locks/unknown/bun.lock: is in no directory of a tested combination",
            "catalog/locks/jobs/yarn.lock: is no lock file the check can read"
        ]
    );
}

#[test]
fn the_sample_project_keeps_the_names_the_modules_are_written_with() {
    let engine = fixture_engine();
    let sample = engine
        .sample(&support::choices(&[("platforms", &["backend"])]))
        .expect("composes");
    assert!(has(&sample, "services/sample-service"));
    assert!(text(&sample, "package.json").contains("scaffold-sample"));
}

#[test]
fn only_names_can_be_fixed_and_only_answers_side_by_side_can_need_each_other() {
    let mut sources = fixture_sources();
    edit(&mut sources, "catalog/questions.toml", |text| {
        text.replacen("kind = \"one\"\n", "kind = \"one\"\nfixed = true\n", 1)
    });
    edit(&mut sources, "catalog/options.toml", |text| {
        text.replacen("rank = 1\n", "rank = 1\nneeds = [\"apache-2.0\"]\n", 1)
    });
    let below: Vec<_> = sources
        .iter()
        .filter_map(|file| {
            let path = file.path.strip_prefix("catalog/")?.to_owned();
            let bytes = file.bytes.clone();
            Some(scaffold_manifest::SourceFile { path, bytes })
        })
        .collect();
    let catalog = Catalog::from_files(&below).expect("readable");
    assert_eq!(catalog.questions[0].kind, QuestionKind::One);
    let found = problems(&sources);
    assert!(found.contains(
        &"catalog/questions.toml: `project.license` is fixed, which only names can be".to_owned()
    ));
    assert!(
        found
            .iter()
            .any(|p| p.contains("needs `apache-2.0`, which cannot be chosen with it")),
        "{found:#?}"
    );
}
