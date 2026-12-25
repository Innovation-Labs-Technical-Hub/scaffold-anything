//! The question tree over the fixture modules.

mod support;

use scaffold_answers::Choice;
use scaffold_catalog::Catalog;
use scaffold_compose::Engine;
use scaffold_manifest::{Library, SourceFile};
use scaffold_questions::{Choices, Coverage, FlowError, QuestionTree};
use support::{choices, edit, engine, fixture_engine, fixture_sources};

/// The keys that are shown one after another, answering with `given` and with
/// the default where it has none.
fn shown(engine: &Engine, given: &Choices) -> Vec<String> {
    shown_by(&engine.questions(), given)
}

fn shown_by(questions: &QuestionTree, given: &Choices) -> Vec<String> {
    let mut answers = Choices::new();
    let mut keys = Vec::new();
    while let Some(step) = questions.next(&answers).expect("answers fit") {
        let answer = given.get(&step.key).unwrap_or(&step.default).clone();
        answers.insert(step.key.clone(), answer);
        keys.push(step.key);
    }
    keys
}

/// Scenario: question-flow: BaaS answer skips back-end questions
#[test]
fn a_hosted_back_end_skips_the_questions_about_an_own_one() {
    let engine = fixture_engine();
    assert_eq!(
        shown(&engine, &choices(&[("baas.use", &["yes"])])),
        [
            "project.license",
            "baas.use",
            "baas.provider",
            "baas.sign-in",
            "baas.payments",
            "baas.observability"
        ]
    );
}

/// Scenario: question-flow: Questions per service
#[test]
fn every_service_has_its_own_language_question() {
    let engine = fixture_engine();
    let shown = shown(&engine, &choices(&[("services", &["api", "worker"])]));
    let languages: Vec<&String> = shown.iter().filter(|k| k.contains("language")).collect();
    assert_eq!(
        languages,
        ["service.api.language", "service.worker.language"]
    );
}

/// The catalog and the modules, without the checks that need both.
fn parts(sources: &[SourceFile]) -> (Catalog, Library) {
    let below = |directory: &str| -> Vec<SourceFile> {
        let files = sources.iter().filter_map(|file| {
            Some(SourceFile {
                path: file.path.strip_prefix(directory)?.to_owned(),
                bytes: file.bytes.clone(),
            })
        });
        files.collect()
    };
    let catalog = Catalog::from_files(&below("catalog/")).expect("a catalog");
    let library = Library::from_files(&below("modules/")).expect("modules");
    (catalog, library)
}

/// The real questions at a time when no platform is built yet.
fn without_a_platform() -> (Catalog, Library) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut sources = scaffold_sources::read(&root).expect("sources are readable");
    sources.retain(|file| !file.path.starts_with("catalog/locks/"));
    edit(&mut sources, "catalog/options.toml", |text| {
        let platforms = "[[option]]\nquestion = \"platforms\"";
        text[..text.find(platforms).expect("it is offered")].to_owned()
    });
    edit(&mut sources, "catalog/matrix.toml", |text| {
        // A combination that chooses a platform, or answers a question about
        // one, has no place without it.
        let has_a_platform = |combination: &&str| {
            combination.contains("\nservice.") || combination.contains("\nplatforms = [\"")
        };
        let combinations: Vec<&str> = text
            .split_inclusive("\n\n")
            .filter(|combination| !has_a_platform(combination))
            .collect();
        combinations.concat().replace("platforms = []\n", "")
    });
    parts(&sources)
}

/// Scenario: question-flow: Untested option hidden
#[test]
fn an_option_that_was_not_tested_with_an_earlier_answer_is_hidden() {
    // The queue and the cache now affect each other, and no combination has
    // both. Loading the engine refuses such a catalog, so its parts are used.
    let mut sources = fixture_sources();
    edit(&mut sources, "modules/infra/cache/module.toml", |text| {
        format!("{text}\n[interaction]\ninteracts_with = [\"feature.queue\"]\n")
    });
    let (catalog, library) = parts(&sources);
    let coverage = Coverage::new(&catalog, &library).expect("combinations");
    let questions = QuestionTree::new(&catalog, &coverage);
    let infrastructure = |jobs: &str| -> Vec<String> {
        let given = choices(&[
            ("project.license", &["mit"]),
            ("baas.use", &["no"]),
            ("platforms", &["backend"]),
            ("services", &["api"]),
            ("service.api.language", &["ts"]),
            ("backend.jobs", &[jobs]),
        ]);
        let step = questions.next(&given).expect("answers fit").expect("open");
        assert_eq!(step.key, "infrastructure.services");
        step.options.iter().map(|o| o.value.clone()).collect()
    };
    assert_eq!(infrastructure("none"), ["database", "cache"]);
    assert_eq!(infrastructure("queue"), ["database"]);
}

/// Scenario: question-flow: Option held back hidden
#[test]
fn an_option_that_is_held_back_is_neither_shown_nor_taken() {
    let mut sources = fixture_sources();
    edit(&mut sources, "catalog/options.toml", |text| {
        text.replace(
            "value = \"cache\"\n",
            "value = \"cache\"\nheld_back = \"Not proven.\"\n",
        )
    });
    let with_cache = choices(&[("infrastructure.services", &["cache"])]);
    let engine = engine(&sources);
    let error = engine.questions().resolve(&with_cache).expect_err("hidden");
    assert_eq!(
        error.to_string(),
        "leave out of the answers what is not offered yet:\n  - `infrastructure.services`: `cache`. Not proven."
    );
    // The checks of the repository prove it like every other one.
    let engine = engine.with_held_back();
    assert!(engine.questions().resolve(&with_cache).is_ok());
}

/// Scenario: question-flow: Several held-back options
#[test]
fn held_back_options_of_different_questions_are_all_named() {
    let mut sources = fixture_sources();
    edit(&mut sources, "catalog/options.toml", |text| {
        text.replace(
            "value = \"cache\"\n",
            "value = \"cache\"\nheld_back = \"No cache.\"\n",
        )
        .replace(
            "value = \"queue\"\n",
            "value = \"queue\"\nheld_back = \"No queue.\"\n",
        )
        .replace(
            "value = \"go\"\n",
            "value = \"go\"\nheld_back = \"No Go.\"\n",
        )
    });
    let chosen = choices(&[
        ("infrastructure.services", &["cache"]),
        ("backend.jobs", &["queue"]),
        ("service.api.language", &["go"]),
    ]);
    let engine = engine(&sources);
    let refused = engine.questions().resolve(&chosen);
    let said = refused.expect_err("held back").to_string();
    for part in ["`cache`. No cache.", "`queue`. No queue.", "`go`. No Go."] {
        assert!(said.contains(part), "no `{part}` in {said}");
    }
}

#[test]
fn an_option_that_refuses_an_earlier_answer_is_hidden() {
    let engine = fixture_engine();
    let next = |language: &str| {
        let given = choices(&[
            ("project.license", &["mit"]),
            ("baas.use", &["no"]),
            ("platforms", &["backend"]),
            ("services", &["api"]),
            ("service.api.language", &[language]),
        ]);
        let step = engine.questions().next(&given).expect("answers fit");
        step.expect("open").key
    };
    assert_eq!(next("ts"), "backend.jobs");
    // The queue does not work with Go, and one option is no question.
    assert_eq!(next("go"), "infrastructure.services");
}

/// Scenario: question-flow: Single remaining option
#[test]
fn a_question_with_one_option_is_answered_without_being_shown() {
    let engine = fixture_engine();
    let shown = shown(&engine, &Choices::new());
    assert!(!shown.contains(&"web.framework".to_owned()), "{shown:?}");
    let answered = engine.questions().resolve(&Choices::new()).expect("fits");
    let framework = answered
        .iter()
        .find(|a| a.key == "web.framework")
        .expect("it is answered");
    assert!(framework.settled);
    assert_eq!(framework.choice, Choice::One("gamma".to_owned()));
}

/// Scenario: question-flow: Nothing to offer yet
#[test]
fn a_question_without_tested_options_is_not_shown() {
    let (catalog, library) = without_a_platform();
    let coverage = Coverage::new(&catalog, &library).expect("combinations");
    let questions = QuestionTree::new(&catalog, &coverage);
    assert!(!questions.offers_a_stack());
    assert_eq!(shown_by(&questions, &Choices::new()), ["project.license"]);
    assert!(fixture_engine().questions().offers_a_stack());
}

/// Scenario: answers-file: Untested answer in a file
#[test]
fn an_answer_that_is_not_offered_names_the_key_and_what_is() {
    let error = fixture_engine()
        .questions()
        .resolve(&choices(&[("service.api.language", &["cobol"])]))
        .expect_err("not offered");
    assert_eq!(
        error.to_string(),
        "`service.api.language`: `cobol` is not offered with the other answers; choose from: ts, go"
    );
}

/// Scenario: answers-file: Unknown key
#[test]
fn a_key_without_a_question_is_refused_with_the_closest_known_one() {
    let error = fixture_engine()
        .questions()
        .resolve(&choices(&[("web.framwork", &["gamma"])]))
        .expect_err("unknown");
    assert_eq!(
        error,
        FlowError::UnknownKey {
            key: "web.framwork".to_owned(),
            closest: Some("web.framework".to_owned()),
        }
    );
}

/// Scenario: answers-file: Key for a question that was not asked
#[test]
fn an_answer_to_a_question_that_does_not_apply_is_refused() {
    for given in [
        choices(&[("baas.provider", &["one"])]),
        choices(&[("service.billing.language", &["ts"])]),
        choices(&[("baas.use", &["yes"]), ("web.framework", &["gamma"])]),
    ] {
        let engine = fixture_engine();
        let error = engine.questions().resolve(&given);
        assert!(
            matches!(error, Err(FlowError::NotAsked { .. })),
            "{error:?}"
        );
    }
}

#[test]
fn a_platform_nobody_built_yet_is_refused_honestly() {
    let (catalog, library) = without_a_platform();
    let coverage = Coverage::new(&catalog, &library).expect("combinations");
    let error = QuestionTree::new(&catalog, &coverage)
        .resolve(&choices(&[("platforms", &["web"])]))
        .expect_err("nothing is offered");
    assert_eq!(
        error.to_string(),
        "`platforms`: `web` is not offered; this version has no tested option here yet"
    );
}

/// Scenario: question-flow: Needed option left out
#[test]
fn an_option_without_the_one_it_needs_is_refused_with_both_names() {
    let mut sources = fixture_sources();
    edit(&mut sources, "catalog/options.toml", |text| {
        let web = "question = \"platforms\"\nvalue = \"web\"\n";
        assert!(text.contains(web));
        text.replace(web, &format!("{web}needs = [\"backend\"]\n"))
    });
    let engine = engine(&sources);
    let refused = engine
        .questions()
        .resolve(&choices(&[("platforms", &["web"])]));
    assert_eq!(
        refused.expect_err("web alone").to_string(),
        "`platforms`: `web` needs `backend`; add it, or leave `web` out"
    );
    for fine in [&["backend"][..], &["backend", "web"], &[]] {
        assert!(
            engine
                .questions()
                .resolve(&choices(&[("platforms", fine)]))
                .is_ok()
        );
    }
    let every = engine.questions().every_combination().expect("answers fit");
    assert!(
        every
            .iter()
            .all(|c| c.get("platforms").is_none_or(|p| p.values() != ["web"]))
    );
}

/// Scenario: question-flow: Another name than the tested one
#[test]
fn a_fixed_name_is_not_asked_and_another_one_is_refused() {
    let mut sources = fixture_sources();
    edit(&mut sources, "catalog/questions.toml", |text| {
        text.replace(
            "default = [\"api\"]\n",
            "default = [\"api\"]\nfixed = true\n",
        )
    });
    edit(&mut sources, "catalog/matrix.toml", |text| {
        text.replace("services = [\"api\", \"worker\"]\n", "")
            .replace(
                "service.api.language = \"ts\"\nservice.worker",
                "service.api",
            )
    });
    let engine = engine(&sources);
    assert!(!shown(&engine, &Choices::new()).contains(&"services".to_owned()));
    let refused = engine
        .questions()
        .resolve(&choices(&[("services", &["orders"])]));
    assert_eq!(
        refused.expect_err("another name").to_string(),
        "`services`: `orders` is not offered with the other answers; choose from: api"
    );
}
