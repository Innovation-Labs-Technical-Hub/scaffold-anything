//! A step of a workflow, as the tests that run one read it.

#![allow(dead_code)] // Each test file uses a part of it.

use std::fs;
use std::path::{Path, PathBuf};

pub const WORKFLOWS: [&str; 2] = [
    ".github/workflows/platforms.yml",
    "modules/stack/mobile/ts/expo/project/.github/workflows/mobile.yml",
];

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

pub fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

pub fn depth(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The lines of the step with this name, comments left out.
pub fn step(workflow: &str, name: &str) -> Vec<String> {
    let title = format!("- name: {name}");
    let mut lines = workflow.lines().skip_while(|line| line.trim() != title);
    let first = lines.next().unwrap_or_else(|| panic!("no step `{name}`"));
    let rest = lines.take_while(|line| line.trim().is_empty() || depth(line) > depth(first));
    std::iter::once(first)
        .chain(rest)
        .filter(|line| !line.trim().is_empty() && !line.trim().starts_with('#'))
        .map(|line| line[depth(first).min(line.len())..].to_owned())
        .collect()
}

/// What a step with a script of several lines sets, and that script.
pub fn parts(lines: &[String]) -> (Vec<(String, String)>, String) {
    let run = lines
        .iter()
        .position(|line| line.trim() == "run: |")
        .expect("a script");
    let settings = lines[..run]
        .iter()
        .filter(|line| depth(line) == 4)
        .filter_map(|line| line.trim().split_once(": "))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    let script = lines[run + 1..]
        .iter()
        .map(|line| line.get(4..).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");
    (settings, script + "\n")
}
