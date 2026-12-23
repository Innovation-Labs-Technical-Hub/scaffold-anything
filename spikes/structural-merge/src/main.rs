//! Prints the merge of the three fixture modules, or writes it to a directory.

use std::fs;
use std::path::Path;

use structural_merge_spike::{
    Layer, merge_json, merge_lines, merge_markdown, merge_toml, merge_yaml,
};

const MODULES: [&str; 3] = ["base", "web", "api"];

fn layers(texts: &[String]) -> Vec<Layer<'_>> {
    MODULES
        .iter()
        .zip(texts)
        .map(|(module, text)| Layer { module, text })
        .collect()
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let out = std::env::args().nth(1);
    for file in [
        "package.json",
        "Cargo.toml",
        "compose.yaml",
        "AGENTS.md",
        ".gitignore",
    ] {
        let texts: Vec<String> = MODULES
            .iter()
            .map(|m| fs::read_to_string(root.join(m).join(file)).expect("fixture"))
            .collect();
        let layers = layers(&texts);
        let merged = match file {
            "package.json" => merge_json(&layers).map_err(|c| c.to_string()),
            "Cargo.toml" => merge_toml(&layers).map_err(|c| c.to_string()),
            "compose.yaml" => merge_yaml(&layers).map_err(|c| c.to_string()),
            "AGENTS.md" => Ok(merge_markdown(&layers)),
            _ => Ok(merge_lines(&layers)),
        }
        .expect("fixtures merge without conflict");
        match &out {
            Some(dir) => fs::write(Path::new(dir).join(file), merged).expect("write"),
            None => println!("===== {file}\n{merged}"),
        }
    }
}
