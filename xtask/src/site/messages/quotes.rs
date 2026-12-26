//! Messages quoted in the middle of a text: in a sentence or a table.

use std::collections::BTreeMap;

/// Before the paragraph or table that quotes these messages, by name.
const MARKER: &str = "<!-- quotes: ";

/// The part of a text before its first value.
fn start(text: &str) -> &str {
    text.split('{').next().unwrap_or_default()
}

/// The inline code of a line.
fn code(line: &str) -> impl Iterator<Item = &str> {
    line.split('`').skip(1).step_by(2)
}

/// The problems of the quotes: a marked block that does not show a message it
/// names, and a message in inline code that no marker names.
pub(super) fn check(known: &BTreeMap<String, String>, pages: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (path, text) in pages {
        let mut lines = text.lines();
        let mut fenced = false;
        while let Some(line) = lines.next() {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
            }
            if fenced {
                continue;
            }
            let names = line.strip_prefix(MARKER);
            let Some(names) = names.and_then(|rest| rest.strip_suffix(" -->")) else {
                for span in code(line) {
                    if let Some((name, _)) = known.iter().find(|(_, text)| *text == span) {
                        problems.push(format!(
                            "{path}: `{span}` is the message `{name}`; mark it with `{MARKER}{name} -->`"
                        ));
                    }
                }
                continue;
            };
            let block: Vec<&str> = lines.by_ref().take_while(|line| !line.is_empty()).collect();
            let spans: Vec<&str> = block.iter().flat_map(|line| code(line)).collect();
            for name in names.split(", ") {
                match known.get(name) {
                    None => problems.push(format!("{path}: there is no message `{name}`")),
                    Some(text) if !spans.contains(&start(text)) => {
                        problems.push(format!("{path}: `{name}` now says: {text}"));
                    }
                    Some(_) => {}
                }
            }
        }
    }
    problems
}
