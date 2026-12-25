//! What the command says about options that are not offered yet.

mod support;

use std::fs;

use support::{scaffold, space, write};

fn refusal(platforms: &str) -> String {
    let space = space();
    let answers = format!("schema = 1\nplatforms = {platforms}\n");
    write(space.path(), "answers.toml", &answers);
    let ran = scaffold(space.path(), &["new", "demo", "--answers", "answers.toml"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(!space.path().join("demo").exists(), "{ran:?}");
    assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 1);
    ran.stderr
}

/// Scenario: question-flow: One held-back option
#[test]
fn a_held_back_option_is_refused_as_not_offered_yet_with_the_reason() {
    let said = refusal(r#"["backend", "web", "mobile"]"#);
    assert_eq!(
        said,
        "error: leave out of the answers what is not offered yet:\n  \
         - `platforms`: `mobile`. Nobody has used its app on a device yet: \
         .github/workflows/platforms.yml does, and has not passed.\n"
    );
}

/// Scenario: question-flow: Several held-back options
#[test]
fn every_held_back_option_in_the_answers_is_named() {
    let said = refusal(r#"["backend", "web", "mobile", "desktop"]"#);
    for part in [
        "not offered yet",
        "\n  - `platforms`: `mobile`. Nobody has used",
        "\n  - `platforms`: `desktop`. Its program has not been made",
    ] {
        assert!(said.contains(part), "no `{part}` in {said}");
    }
}
