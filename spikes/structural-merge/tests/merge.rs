//! The merge of three fixture modules matches the reviewed expected files,
//! is repeatable, and refuses conflicting values.

use std::fs;
use std::path::Path;

use structural_merge_spike::{
    Conflict, Layer, merge_json, merge_lines, merge_markdown, merge_toml, merge_yaml,
};

const MODULES: [&str; 3] = ["base", "web", "api"];

fn fixtures(file: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    MODULES
        .iter()
        .map(|m| fs::read_to_string(root.join(m).join(file)).expect("fixture"))
        .collect()
}

fn expected(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/expected")
        .join(file);
    fs::read_to_string(path).expect("expected file")
}

fn layers(texts: &[String]) -> Vec<Layer<'_>> {
    MODULES
        .iter()
        .zip(texts)
        .map(|(module, text)| Layer { module, text })
        .collect()
}

#[test]
fn json_merges_in_module_order_with_unions_for_lists() {
    let texts = fixtures("package.json");
    assert_eq!(
        merge_json(&layers(&texts)).expect("no conflict"),
        expected("package.json")
    );
}

#[test]
fn toml_keeps_comments_and_places_new_tables_after_existing_ones() {
    let texts = fixtures("Cargo.toml");
    let merged = merge_toml(&layers(&texts)).expect("no conflict");
    assert_eq!(merged, expected("Cargo.toml"));
    assert!(merged.contains("# Every crate uses the same edition."));
    assert!(merged.contains("# Versions come from the catalog."));
}

#[test]
fn yaml_merge_keeps_the_first_layers_comments() {
    let texts = fixtures("compose.yaml");
    let merged = merge_yaml(&layers(&texts)).expect("no conflict");
    assert_eq!(merged, expected("compose.yaml"));
    assert!(merged.contains("# Catches every email sent in development (example)."));
}

#[test]
fn yaml_include_lists_merge_without_touching_module_files() {
    let texts = fixtures("compose.include.yaml");
    let merged = merge_yaml(&layers(&texts)).expect("no conflict");
    assert_eq!(merged, expected("compose.include.yaml"));
}

#[test]
fn markdown_merges_sections_by_heading_and_keeps_lists_tight() {
    let texts = fixtures("AGENTS.md");
    let merged = merge_markdown(&layers(&texts));
    assert_eq!(merged, expected("AGENTS.md"));
    assert!(merged.contains("- `mise run check`: every check\n- `mise run dev:web`"));
}

#[test]
fn line_lists_keep_each_pattern_once_under_its_comment() {
    let texts = fixtures(".gitignore");
    assert_eq!(merge_lines(&layers(&texts)), expected(".gitignore"));
}

#[test]
fn merging_twice_gives_the_same_bytes() {
    for file in ["package.json", "Cargo.toml", "compose.yaml"] {
        let texts = fixtures(file);
        let run = |texts: &[String]| match file {
            "package.json" => merge_json(&layers(texts)),
            "Cargo.toml" => merge_toml(&layers(texts)),
            _ => merge_yaml(&layers(texts)),
        };
        assert_eq!(run(&texts), run(&texts), "{file}");
    }
}

fn conflict(path: &str) -> Conflict {
    Conflict {
        path: path.to_owned(),
        first: "base".to_owned(),
        second: "web".to_owned(),
    }
}

#[test]
fn the_same_json_key_with_two_values_is_a_conflict() {
    let base = Layer {
        module: "base",
        text: r#"{"packageManager": "bun@1"}"#,
    };
    let web = Layer {
        module: "web",
        text: r#"{"packageManager": "pnpm@10"}"#,
    };
    assert_eq!(merge_json(&[base, web]), Err(conflict("/packageManager")));
}

#[test]
fn the_same_toml_key_with_two_values_is_a_conflict() {
    let base = Layer {
        module: "base",
        text: "[workspace]\nresolver = \"3\"\n",
    };
    let web = Layer {
        module: "web",
        text: "[workspace]\nresolver = \"2\"\n",
    };
    assert_eq!(
        merge_toml(&[base, web]),
        Err(conflict("/workspace/resolver"))
    );
}

#[test]
fn the_same_yaml_key_with_two_values_is_a_conflict() {
    let base = Layer {
        module: "base",
        text: "services:\n  web:\n    image: a\n",
    };
    let web = Layer {
        module: "web",
        text: "services:\n  web:\n    image: b\n",
    };
    assert_eq!(
        merge_yaml(&[base, web]),
        Err(conflict("/services/web/image"))
    );
}
