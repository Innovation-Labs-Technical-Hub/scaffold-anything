use scaffold_answers::Given;

use super::*;
use crate::release::archive::{self, TARGETS};
use crate::release::{collect, page};

/// The combinations the release page says are offered.
fn offered_on_the_page() -> Vec<String> {
    let page = page::notes("1.0.0").expect("the built-in catalog");
    page.lines()
        .filter(|line| line.ends_with("| yes |"))
        .filter_map(|line| line.split('`').nth(1))
        .map(str::to_owned)
        .collect()
}

/// Stands for a command: it records one file, whose hash says what the answers
/// were, and `other` for the combination named.
fn command(other: Option<&'static str>) -> impl Fn(&Path, &Path) -> Result<(), String> {
    move |answers, project| {
        let text = fs::read_to_string(answers).expect("the answers");
        Given::parse(&text).expect("answers the command reads");
        let state = project.join(".scaffold");
        fs::create_dir_all(&state).expect("a directory");
        let hash = if other.is_some_and(|id| project.ends_with(id)) {
            "other"
        } else {
            "same"
        };
        let generator = "[generator]\ncatalog = \"f0\"\n";
        fs::write(state.join("answers.toml"), generator).expect("written");
        let files = format!("[[file]]\npath = \"README.md\"\nsha256 = \"{hash}\"\n");
        fs::write(state.join("files.toml"), files).expect("written");
        Ok(())
    }
}

fn recorded(create: &Create) -> String {
    let work = tempfile::tempdir().expect("a directory");
    let to = work.path().join("project.txt");
    record(work.path(), &to, create).expect("recorded");
    fs::read_to_string(to).expect("written")
}

/// Scenario: release: Every offered combination is created
#[test]
fn every_offered_combination_is_created_and_recorded() {
    let ids = offered_on_the_page();
    assert!(ids.len() > 1, "{ids:?}");
    let expected: String = ids
        .iter()
        .flat_map(|id| {
            [
                format!("{id}: catalog f0\n"),
                format!("{id}: same  README.md\n"),
            ]
        })
        .collect();
    assert_eq!(recorded(&command(None)), expected);
}

/// Scenario: release: Every offered combination is created
#[test]
fn each_combination_is_asked_for_with_its_own_answers() {
    let answers: std::collections::BTreeMap<String, String> =
        offered().expect("offered").into_iter().collect();
    let apache = Given::parse(&answers["apache"]).expect("answers");
    assert_eq!(apache.choices["project.license"].values(), ["apache-2.0"]);
    assert_eq!(apache.choices["platforms"].values(), [""; 0]);
    assert_eq!(apache.year, Some(2026));
    let tenants = Given::parse(&answers["tenants"]).expect("answers");
    assert_eq!(
        tenants.choices["service.api.tenancy"].values(),
        ["shared-schema"]
    );
}

/// Scenario: release: Every offered combination is created
#[test]
fn a_combination_that_cannot_be_created_stops_the_record() {
    let work = tempfile::tempdir().expect("a directory");
    let to = work.path().join("project.txt");
    let refused = record(work.path(), &to, &|_, _| Err("refused".to_owned()));
    let first = offered_on_the_page().remove(0);
    assert_eq!(refused, Err(format!("{first}: refused")));
    assert!(!to.exists());
}

/// Scenario: release: Difference in one combination only
#[test]
fn another_file_in_one_combination_only_stops_the_release() {
    let directory = tempfile::tempdir().expect("a directory");
    let usual = recorded(&command(None));
    let other = recorded(&command(Some("apache")));
    for target in TARGETS {
        for file in [
            archive::name(target, "1.0.0").1,
            archive::bill(target, "1.0.0"),
        ] {
            fs::write(directory.path().join(file), "abc").expect("written");
        }
        let text = if target == "x86_64-pc-windows-msvc" {
            &other
        } else {
            &usual
        };
        let file = directory.path().join(collect::project_file(target));
        fs::write(file, text).expect("written");
    }
    let refused = collect::assemble(directory.path(), "1.0.0").expect_err("differs");
    for part in ["x86_64-pc-windows-msvc", "+ apache: other  README.md"] {
        assert!(refused.contains(part), "no `{part}` in {refused}");
    }
    assert!(!directory.path().join(collect::SUMS).exists());
}
