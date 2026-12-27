//! Whether the documentation site still says that something is not released.
//! `CONTRIBUTING.md` asks for that note, and for its end with the release.

use std::path::Path;

use serde_json::Value;

/// What a page says about something the last release does not have.
pub const NOTE: &str = "not released yet";
const PAGES: &str = "docs/pages/";
/// Where the texts are that go into generated pages, and how they end. What
/// else goes into one is part of `xtask`, and the tests of the site read it.
const TEXTS: [(&str, &str); 2] = [("catalog/", "toml"), ("crates/cli/src/messages/", "toml")];

/// Why what the site is made of holds a release of `commit` back. `ask` and
/// `file` are those of the gate.
pub fn refusals(
    commit: &str,
    ask: &dyn Fn(&str) -> Result<Value, String>,
    file: &dyn Fn(&str) -> Result<String, String>,
) -> Result<Vec<String>, String> {
    let path = format!("repos/{{owner}}/{{repo}}/git/trees/{commit}?recursive=1");
    let answer = ask(&path)?;
    let files = answer["tree"]
        .as_array()
        .filter(|_| answer["truncated"] == false)
        .ok_or("GitHub did not name every file of the commit")?;
    let paths = files.iter().filter_map(|file| file["path"].as_str());
    let (pages, others): (Vec<&str>, Vec<&str>) = paths
        .partition(|path| path.starts_with(PAGES) && (ends_in(path, "md") || ends_in(path, "mdx")));
    if pages.is_empty() {
        return Ok(vec![format!("{PAGES}: the commit has no page there")]);
    }
    let texts = others.into_iter().filter(|path| {
        let mut places = TEXTS.iter();
        places.any(|(place, ending)| path.starts_with(place) && ends_in(path, ending))
    });
    let mut refusals = Vec::new();
    for path in pages.into_iter().chain(texts) {
        if has_note(&file(path)?) {
            refusals.push(format!("{path}: still says `{NOTE}`"));
        }
    }
    Ok(refusals)
}

fn ends_in(path: &str, ending: &str) -> bool {
    Path::new(path).extension().is_some_and(|it| it == ending)
}

/// Whether `text` has the note, as it is written or as a reader sees it.
pub fn has_note(text: &str) -> bool {
    [text, &shown(text)].into_iter().any(|text| {
        // The note can go on in the next line, and begin a sentence.
        let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        words.join(" ").contains(NOTE)
    })
}

/// `text` without the markup that can stand inside a sentence.
fn shown(text: &str) -> String {
    let text = text.replace("&nbsp;", " ");
    let text = without(&text, "<", '>', " ");
    // A link shows what is in its first brackets.
    let text = without(&text, "](", ')', "");
    let text = without(&text, "][", ']', "");
    let lines: Vec<&str> = text
        .lines()
        // The marks of a quotation.
        .map(|line| line.trim_start_matches(|c: char| c == '>' || c.is_whitespace()))
        .collect();
    let unseen = ['\u{200b}', '\u{200c}', '\u{200d}', '\u{2060}', '\u{feff}'];
    let marks = ['*', '_', '`', '~', '[', ']', '\\'];
    lines.join("\n").replace(marks, "").replace(unseen, "")
}

/// `text` with `instead` for each part from `open` to the next `close`.
fn without(text: &str, open: &str, close: char, instead: &str) -> String {
    let mut parts = text.split(open);
    let mut kept = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (before, after) = part
            .split_once(close)
            .map_or((open, part), |(_, after)| (instead, after));
        kept.push_str(before);
        kept.push_str(after);
    }
    kept
}

#[cfg(test)]
mod tests;
