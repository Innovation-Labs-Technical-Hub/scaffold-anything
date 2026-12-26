use std::fs;
use std::path::Path;

use super::check;

const EN: &str = include_str!("../../../../crates/cli/src/messages/en.toml");

/// The hand-written pages as they are.
fn pages() -> Vec<(String, String)> {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/pages");
    ["guides/doctor.md", "help/problems.md"]
        .iter()
        .map(|page| {
            let text = fs::read_to_string(from.join(page)).expect("a page");
            ((*page).to_owned(), text.replace('\r', ""))
        })
        .collect()
}

fn refused(en: &str, pages: &[(String, String)]) -> String {
    check(en, pages).expect_err("refused").join("\n")
}

/// Scenario: documentation-site: Messages of the command
#[test]
fn a_changed_new_or_missing_message_is_named() {
    assert_eq!(check(EN, &pages()), Ok(()));
    let changed = EN.replace("is in order.", "is fine.");
    let said = refused(&changed, &pages());
    assert!(said.contains("guides/doctor.md") && said.contains("doctor.healthy"));
    let more = EN.replace("[error]\n", "[error]\nnew_one = \"something new\"\n");
    assert!(refused(&more, &pages()).contains("error.new_one"));
    let section = format!("{EN}\n[another]\nx = \"y\"\n");
    assert!(refused(&section, &pages()).contains("[another]"));
    // A message the check page leaves out, though the other page has it.
    let mut without = pages();
    without[0].1 = without[0].1.replace("message: doctor.state", "gone");
    let said = refused(EN, &without);
    assert!(said.contains("guides/doctor.md has no entry for `doctor.state`"));
    // Nor the other way round.
    let mut without = pages();
    without[1].1 = without[1].1.replace("message: error.stopped", "gone");
    assert!(refused(EN, &without).contains("`error.stopped`"));
}

#[test]
fn a_marker_needs_its_text_and_a_known_name() {
    let page = |text: &str| vec![("a.md".to_owned(), text.to_owned())];
    let said = refused(EN, &page("<!-- message: error.none -->\n```text\nx\n```\n"));
    assert!(
        said.contains("a.md: there is no message `error.none`"),
        "{said}"
    );
    let said = refused(EN, &page("<!-- message: error.stopped -->\nStopped.\n"));
    assert!(
        said.contains("a.md: `error.stopped` is not followed"),
        "{said}"
    );
}

#[test]
fn a_skipped_message_that_is_gone_is_named() {
    let without = EN.replace(
        "\nnext = \"README.md there",
        "\nfollowing = \"README.md there",
    );
    assert!(refused(&without, &pages()).contains("`done.next`"));
}
