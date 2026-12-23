//! The engine over the fixture modules, and ways to change them.

#![allow(dead_code)] // Each test file uses a part of it.

use std::path::Path;

use scaffold_answers::{Answers, Choice, Project, Slug};
use scaffold_compose::Engine;
use scaffold_manifest::SourceFile;
use scaffold_questions::Choices;
use scaffold_tree::{Tree, TreePath};

pub fn fixture_sources() -> Vec<SourceFile> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    scaffold_sources::read(&root).expect("fixtures are readable")
}

pub fn fixture_engine() -> Engine {
    engine(&fixture_sources())
}

pub fn engine(sources: &[SourceFile]) -> Engine {
    Engine::load(sources, "0.0.0").unwrap_or_else(|problems| panic!("{problems:#?}"))
}

/// The problems that loading reports, as text.
pub fn problems(sources: &[SourceFile]) -> Vec<String> {
    Engine::load(sources, "0.0.0")
        .err()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Changes the content of one source file; an unknown path adds the file.
pub fn edit(sources: &mut Vec<SourceFile>, path: &str, change: impl FnOnce(&str) -> String) {
    if let Some(file) = sources.iter_mut().find(|file| file.path == path) {
        let text = String::from_utf8(file.bytes.clone()).expect("text");
        file.bytes = change(&text).into_bytes();
    } else {
        sources.push(SourceFile {
            path: path.to_owned(),
            bytes: change("").into_bytes(),
        });
    }
}

pub fn choices(list: &[(&str, &[&str])]) -> Choices {
    list.iter()
        .map(|(key, values)| {
            let choice = match *key {
                "platforms" | "services" | "infrastructure.services" => {
                    Choice::Many(values.iter().map(|v| (*v).to_owned()).collect())
                }
                _ => Choice::One(values[0].to_owned()),
            };
            ((*key).to_owned(), choice)
        })
        .collect()
}

pub fn answers(list: &[(&str, &[&str])]) -> Answers {
    Answers {
        project: Project {
            name: "Order Desk".to_owned(),
            slug: Slug::new("order-desk").expect("valid"),
            copyright_holder: "Acme".to_owned(),
            year: 2026,
        },
        choices: choices(list),
    }
}

pub fn text(tree: &Tree, path: &str) -> String {
    let file = tree
        .get(&TreePath::new(path).expect("valid path"))
        .unwrap_or_else(|| panic!("{path} is not in the tree"));
    String::from_utf8(file.bytes.clone()).expect("text")
}

pub fn has(tree: &Tree, path: &str) -> bool {
    tree.iter()
        .any(|(p, _)| p.as_str() == path || p.as_str().starts_with(&format!("{path}/")))
}
