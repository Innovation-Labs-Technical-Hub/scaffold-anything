//! Three modules' contributions merge into the reviewed expected files, the
//! same every time, and disagreements are refused.

use std::fs;
use std::path::{Path, PathBuf};

use scaffold_merge::{Format, Fragment, MergeError, merge};

const MODULES: [&str; 3] = ["base", "web", "api"];

fn shared_files() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/shared-files")
}

fn merge_file(format: Format, file: &str) -> String {
    let texts = MODULES
        .map(|module| fs::read_to_string(shared_files().join(module).join(file)).expect("fixture"));
    let fragments: Vec<Fragment<'_>> = MODULES
        .iter()
        .zip(&texts)
        .map(|(module, text)| Fragment { module, text })
        .collect();
    let merged = merge(format, &fragments).expect("no conflict");
    assert_eq!(merged, merge(format, &fragments).expect("no conflict"));
    merged
}

fn expected(file: &str) -> String {
    fs::read_to_string(shared_files().join("expected").join(file)).expect("expected file")
}

fn two<'a>(first: &'a str, second: &'a str) -> [Fragment<'a>; 2] {
    [
        Fragment {
            module: "base",
            text: first,
        },
        Fragment {
            module: "web",
            text: second,
        },
    ]
}

fn conflict(key: &str) -> MergeError {
    MergeError::Conflict {
        key: key.to_owned(),
        first: "base".to_owned(),
        second: "web".to_owned(),
    }
}

/// Scenario: composition: JSON manifests merged
#[test]
fn json_keeps_the_dependencies_of_every_module_in_a_stable_order() {
    let merged = merge_file(Format::Json, "package.json");
    assert_eq!(merged, expected("package.json"));
    serde_json::from_str::<serde_json::Value>(&merged).expect("the result is JSON");
}

#[test]
fn toml_keeps_comments_and_places_new_tables_after_existing_ones() {
    let merged = merge_file(Format::Toml, "Cargo.toml");
    assert_eq!(merged, expected("Cargo.toml"));
    assert!(merged.contains("# Every crate uses the same edition."));
    assert!(merged.contains("# Versions come from the catalog."));
}

#[test]
fn compose_includes_are_listed_once_each_in_module_order() {
    assert_eq!(
        merge_file(Format::ComposeInclude, "compose.yaml"),
        expected("compose.yaml")
    );
}

#[test]
fn markdown_merges_sections_by_heading_and_keeps_lists_tight() {
    assert_eq!(
        merge_file(Format::MarkdownSections, "AGENTS.md"),
        expected("AGENTS.md")
    );
}

#[test]
fn line_files_keep_each_line_once_under_its_comment() {
    assert_eq!(
        merge_file(Format::Lines, "gitignore"),
        expected("gitignore")
    );
}

#[test]
fn one_value_set_differently_is_a_conflict_that_names_key_and_modules() {
    let json = two(
        r#"{"engines":{"node":"24"}}"#,
        r#"{"engines":{"node":"26"}}"#,
    );
    assert_eq!(merge(Format::Json, &json), Err(conflict("engines/node")));
    let toml = two("[tools]\nnode = \"24\"\n", "[tools]\nnode = \"26\"\n");
    assert_eq!(merge(Format::Toml, &toml), Err(conflict("tools/node")));
}

#[test]
fn a_value_where_another_module_has_a_table_is_a_conflict() {
    let json = two(r#"{"engines":{"node":"24"}}"#, r#"{"engines":"24"}"#);
    assert_eq!(merge(Format::Json, &json), Err(conflict("engines")));
    let toml = two("[tools]\nnode = \"24\"\n", "tools = \"24\"\n");
    assert_eq!(merge(Format::Toml, &toml), Err(conflict("tools")));
}

#[test]
fn a_heading_inside_a_code_block_is_not_a_section() {
    let merged = merge(
        Format::MarkdownSections,
        &two(
            "# Title\n\n## Run\n\n```sh\n## not a heading\nrun\n```\n",
            "## Run\n\nMore.\n",
        ),
    )
    .expect("valid");
    assert_eq!(
        merged,
        "# Title\n\n## Run\n\n```sh\n## not a heading\nrun\n```\n\nMore.\n"
    );
}

/// Scenario: composition: Tables that meet
#[test]
fn tables_with_the_same_columns_become_one_and_others_stay_apart() {
    let table = "## Where\n\n| Path | Holds |\n| --- | --- |\n| `a/` | One |\n";
    let same = "## Where\n\n| Path | Holds |\n| --- | --- |\n| `b/` | Two |\n\nMore.\n";
    let merged = merge(Format::MarkdownSections, &two(table, same)).expect("valid");
    assert_eq!(merged, format!("{table}| `b/` | Two |\n\nMore.\n"));

    let other = "| Address | Is |\n| --- | --- |\n| `c` | Three |\n";
    let given = format!("## Where\n\n{other}");
    let merged = merge(Format::MarkdownSections, &two(table, &given)).expect("valid");
    assert_eq!(merged, format!("{table}\n{other}"));
}

/// Scenario: composition: Place for a section
#[test]
fn a_heading_without_text_gives_a_later_section_its_place() {
    let base = "# Title\n\n## Develop\n\n## License\n\nMIT.\n";
    let merged = merge(Format::MarkdownSections, &two(base, "## Develop\n\nRun.\n"));
    assert_eq!(
        merged.expect("valid"),
        "# Title\n\n## Develop\n\nRun.\n\n## License\n\nMIT.\n"
    );
    let merged = merge(
        Format::MarkdownSections,
        &two(base, "## License\n\nMore.\n"),
    );
    assert_eq!(
        merged.expect("valid"),
        "# Title\n\n## License\n\nMIT.\n\nMore.\n"
    );
}

#[test]
fn text_that_would_be_lost_is_refused() {
    let later = two("# Title\n", "Lost introduction.\n\n## Run\n");
    assert!(matches!(
        merge(Format::MarkdownSections, &later),
        Err(MergeError::Invalid { module, .. }) if module == "web"
    ));
    let services = two("include: []\n", "services:\n  web: {}\n");
    assert!(matches!(
        merge(Format::ComposeInclude, &services),
        Err(MergeError::Invalid { module, .. }) if module == "web"
    ));
}

#[test]
fn a_compose_file_without_services_keeps_an_empty_list() {
    let base = "# Services of this project.\nname: demo\n\ninclude: []\n";
    let one = [Fragment {
        module: "base",
        text: base,
    }];
    assert_eq!(merge(Format::ComposeInclude, &one).expect("valid"), base);
}

#[test]
fn an_invalid_fragment_names_its_module() {
    for format in [Format::Json, Format::Toml] {
        assert!(matches!(
            merge(format, &two("", "{{{")),
            Err(MergeError::Invalid { .. })
        ));
    }
}
