//! What is refused while options are held back. The built-in catalog holds
//! none, so these tests hold the two apps back again.

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::process::ExitCode;

use scaffold_answers::Choice;
use scaffold_compose::Engine;
use scaffold_manifest::SourceFile;
use support::space;

/// The built-in sources with the two apps held back.
fn holding_the_apps() -> Vec<SourceFile> {
    let mut sources = scaffold_sources::embedded();
    let file = sources
        .iter_mut()
        .find(|file| file.path == "catalog/options.toml")
        .expect("the options");
    let mut text = String::from_utf8(file.bytes.clone()).expect("text");
    for app in ["mobile", "desktop"] {
        let value = format!("value = \"{app}\"\n");
        assert!(text.contains(&value), "no {app}");
        text = text.replace(&value, &format!("{value}held_back = \"No {app} yet.\"\n"));
    }
    file.bytes = text.into_bytes();
    sources
}

/// What the command says about an answers file with these platforms, after it
/// is seen to write nothing.
fn refusal(platforms: &[&str]) -> String {
    let sources = holding_the_apps();
    let space = space();
    let list: Vec<String> = platforms.iter().map(|one| format!("\"{one}\"")).collect();
    let answers = space.path().join("answers.toml");
    let text = format!("schema = 1\nplatforms = [{}]\n", list.join(", "));
    fs::write(&answers, text).expect("written");
    let target = space.path().join("demo");
    let arguments = [
        "scaffold".into(),
        "new".into(),
        target.into(),
        "--answers".into(),
        answers.into(),
    ];
    let code = scaffold_cli::run(arguments, &sources);
    assert_eq!(format!("{code:?}"), format!("{:?}", ExitCode::from(1)));
    assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 1);

    let engine = Engine::load(&sources, "0.0.0").expect("sources that load");
    let many = platforms.iter().map(|one| (*one).to_owned()).collect();
    let choices = BTreeMap::from([("platforms".to_owned(), Choice::Many(many))]);
    let refused = engine.questions().resolve(&choices);
    refused.expect_err("held back").to_string()
}

/// Scenario: question-flow: One held-back option
#[test]
fn a_held_back_option_is_refused_as_not_offered_yet_with_the_reason() {
    assert_eq!(
        refusal(&["backend", "web", "mobile"]),
        "leave out of the answers what is not offered yet:\n  \
         - `platforms`: `mobile`. No mobile yet."
    );
}

/// Scenario: question-flow: Several held-back options
#[test]
fn every_held_back_option_in_the_answers_is_named() {
    let said = refusal(&["backend", "web", "mobile", "desktop"]);
    for part in [
        "not offered yet",
        "\n  - `platforms`: `mobile`. No mobile yet.",
        "\n  - `platforms`: `desktop`. No desktop yet.",
    ] {
        assert!(said.contains(part), "no `{part}` in {said}");
    }
}
