use serde_json::json;

use super::*;

const PAGE: (&str, &str) = ("docs/pages/index.md", "What scaffold is");

/// Why a commit with these files is held back.
fn held_back_by(files: &[(&str, &str)]) -> Vec<String> {
    let named: Vec<Value> = files
        .iter()
        .map(|(name, _)| json!({ "path": name }))
        .collect();
    let ask =
        |_: &str| -> Result<Value, String> { Ok(json!({ "tree": named, "truncated": false })) };
    let file = |path: &str| -> Result<String, String> {
        let found = files.iter().find(|(name, _)| *name == path);
        found
            .map(|(_, text)| (*text).to_owned())
            .ok_or_else(|| format!("asked for {path}"))
    };
    refusals("commit", &ask, &file).expect("GitHub answers")
}

/// Scenario: release: Page about something that is not released
#[test]
fn a_note_is_found_in_any_case_and_over_two_lines() {
    for text in [
        "**Not released yet:** a new question.",
        "NOT released yet",
        "Exit code 1 (not released\n  yet: 0 before).",
    ] {
        assert!(has_note(text), "{text}");
    }
    assert!(!has_note("It is released, and not yet changed."));
}

/// Scenario: release: Note with markup inside its words
#[test]
fn markup_inside_the_words_does_not_hide_a_note() {
    for text in [
        "not **released** yet",
        "**Not** released yet",
        "_not_ `released` ~~yet~~",
        "not [released](https://example.com/releases) yet",
        "not [released][releases] yet",
        "not&nbsp;released yet",
        "not released<br>yet",
        "not released<br />\nyet",
        "not <strong>released</strong> yet",
        "not released\\\nyet",
        "not re\u{200b}leased yet",
        "> not released\n> yet",
        "> > not released\n> > yet",
    ] {
        assert!(has_note(text), "{text}");
    }
    // What is written inside markup counts as well.
    assert!(has_note("<abbr title=\"not released yet\">new</abbr>"));
    assert!(has_note("<!-- not released yet -->"));
    // Markup between other words makes no note of them.
    assert!(!has_note("not **released** and _yet_ to come"));
}

/// Scenario: release: Note in a text that a page is generated from
#[test]
fn a_note_in_what_the_pages_are_generated_from_is_named() {
    let note = "held_back = \"Not released yet.\"";
    assert_eq!(
        held_back_by(&[
            PAGE,
            ("catalog/options.toml", note),
            ("catalog/messages/en.toml", note),
            ("crates/cli/src/messages/en.toml", note),
        ]),
        [
            "catalog/options.toml: still says `not released yet`",
            "catalog/messages/en.toml: still says `not released yet`",
            "crates/cli/src/messages/en.toml: still says `not released yet`",
        ]
    );
}

/// Scenario: release: Page about something that is not released
#[test]
fn only_what_the_site_is_made_of_is_read_for_the_note() {
    let note = "Not released yet.";
    let others = [
        ("CONTRIBUTING.md", note),
        ("catalog/locks/defaults/bun.lock", note),
        ("docs/pages/picture.svg", note),
        ("fixtures/catalog/options.toml", note),
        ("fixtures/docs/pages/index.md", note),
    ];
    let files: Vec<_> = others.into_iter().chain([PAGE]).collect();
    assert_eq!(held_back_by(&files), [""; 0]);
    // Pages that moved would be read by nobody.
    assert_eq!(
        held_back_by(&others),
        ["docs/pages/: the commit has no page there"]
    );
}

/// Scenario: release: Page about something that is not released
#[test]
fn the_note_is_the_one_the_instructions_ask_for() {
    let instructions = include_str!("../../../../CONTRIBUTING.md");
    assert!(instructions.contains(&format!("\"{NOTE}\"")));
}

#[test]
fn a_list_of_files_that_is_cut_off_proves_nothing() {
    let ask = |_: &str| -> Result<Value, String> { Ok(json!({ "tree": [], "truncated": true })) };
    let file = |path: &str| -> Result<String, String> { panic!("read {path}") };
    assert!(refusals("commit", &ask, &file).is_err());
}

#[test]
fn a_page_that_cannot_be_read_proves_nothing() {
    let tree = json!({ "tree": [{ "path": PAGE.0 }], "truncated": false });
    let ask = |_: &str| -> Result<Value, String> { Ok(tree.clone()) };
    let file = |path: &str| -> Result<String, String> { Err(format!("{path}: no answer")) };
    assert_eq!(
        refusals("commit", &ask, &file),
        Err("docs/pages/index.md: no answer".to_owned())
    );
}
