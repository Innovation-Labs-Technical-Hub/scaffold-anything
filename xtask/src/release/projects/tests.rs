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
    // Of the bytes the stand-in writes to `files.toml`, from `sha256sum`.
    let record = "44a229161f83dd3c354f1d0f83225b02abe270b3a7163e35ec8b3d5ae443cdea";
    let expected: String = ids
        .iter()
        .flat_map(|id| {
            [
                format!("{id}: catalog f0\n"),
                format!("{id}: same  README.md\n"),
                format!("{id}: {record}  .scaffold/files.toml\n"),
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

/// A release in which Windows recorded `windows` and the others `usual`.
fn assembled(usual: &str, windows: &str) -> Result<(), String> {
    let directory = tempfile::tempdir().expect("a directory");
    for target in TARGETS {
        for file in [
            archive::name(target, "1.0.0").1,
            archive::bill(target, "1.0.0"),
        ] {
            fs::write(directory.path().join(file), "abc").expect("written");
        }
        let text = if target == "x86_64-pc-windows-msvc" {
            windows
        } else {
            usual
        };
        let file = directory.path().join(collect::project_file(target));
        fs::write(file, text).expect("written");
    }
    let assembled = collect::assemble(directory.path(), "1.0.0");
    let has_sums = directory.path().join(collect::SUMS).exists();
    assert_eq!(has_sums, assembled.is_ok());
    assembled
}

/// Scenario: release: Difference in one combination only
#[test]
fn another_file_in_one_combination_only_stops_the_release() {
    let usual = recorded(&command(None));
    let other = recorded(&command(Some("apache")));
    let refused = assembled(&usual, &other).expect_err("differs");
    for part in ["x86_64-pc-windows-msvc", "+ apache: other  README.md"] {
        assert!(refused.contains(part), "no `{part}` in {refused}");
    }
}

/// Scenario: release: Difference in one combination only
#[test]
fn another_record_of_the_files_alone_stops_the_release() {
    let usual = recorded(&command(None));
    // The same files with the same hashes, and `files.toml` with one line more.
    let other = recorded(&|answers, project| {
        command(None)(answers, project)?;
        if project.ends_with("apache") {
            let path = project.join(".scaffold/files.toml");
            let text = fs::read_to_string(&path).expect("written");
            fs::write(&path, format!("{text}# else\n")).expect("written");
        }
        Ok(())
    });
    let refused = assembled(&usual, &other).expect_err("differs");
    for part in [
        "x86_64-pc-windows-msvc",
        "+ apache: ",
        ".scaffold/files.toml",
    ] {
        assert!(refused.contains(part), "no `{part}` in {refused}");
    }
    assert!(!refused.contains("README.md"), "{refused}");
}

/// Every file below `directory`, by its path from `project` with `/`.
fn files_below(project: &Path, directory: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(directory).expect("a directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            files_below(project, &path, found);
        } else {
            let inside = path.strip_prefix(project).expect("below the project");
            let names: Vec<_> = inside.iter().map(|name| name.to_string_lossy()).collect();
            found.push(names.join("/"));
        }
    }
}

/// Scenario: release: Every offered combination is created
#[test]
fn the_record_holds_every_file_of_a_new_project_with_the_hash_of_its_bytes() {
    let work = tempfile::tempdir().expect("a directory");
    let project = work.path().join("project");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let directory = project.to_str().expect("UTF-8");
    crate::locks::project(&root, "defaults", directory).expect("a project");

    let mut files = Vec::new();
    files_below(&project, &project, &mut files);
    let mut expected: Vec<String> = files
        .iter()
        .map(|file| {
            let bytes = fs::read(project.join(file)).expect("read");
            format!("{}  {file}", collect::sha256(&bytes))
        })
        .collect();
    expected.sort();
    let mut recorded = written(&project).expect("recorded");
    assert!(recorded.remove(0).starts_with("catalog "));
    recorded.sort();
    assert_eq!(recorded, expected);
}
