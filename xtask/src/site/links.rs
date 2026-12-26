//! Whether every address of the built site leads somewhere when the site is
//! served below its base path. Addresses a script makes while a page runs are
//! not seen.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use super::html::{self, Element};

/// Where the site is served from.
pub const ORIGIN: &str = "https://innovation-labs-technical-hub.github.io";
/// The path below that origin.
pub const BASE: &str = "/scaffold-anything/";
/// The page shown for an address that does not exist. It has none of its own.
const NOT_FOUND: &str = "404.html";

/// What the check of a built site found.
#[derive(Debug, Default)]
pub struct Report {
    /// How many addresses of the site itself were followed.
    pub followed: usize,
    /// Each address that leads nowhere, with its page.
    pub problems: Vec<String>,
}

/// What was built: the files by their path with `/`, and the anchors of the pages.
struct Built {
    files: BTreeSet<String>,
    anchors: BTreeMap<String, BTreeSet<String>>,
}

/// Follows every address of the pages and styles built into `dist`.
pub fn check(dist: &Path) -> Result<Report, String> {
    let mut built = Built {
        files: files(dist)?,
        anchors: BTreeMap::new(),
    };
    // Each address with the file it stands in.
    let mut addresses = Vec::new();
    for file in &built.files {
        let is_page = has_ending(file, "html");
        if !is_page && !has_ending(file, "css") {
            continue;
        }
        let path = dist.join(file);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if is_page {
            let elements = html::elements(&text);
            let anchors = elements
                .iter()
                .filter_map(|e| {
                    e.get("id")
                        .or_else(|| e.get("name").filter(|_| e.name == "a"))
                })
                .map(str::to_owned)
                .collect();
            built.anchors.insert(file.clone(), anchors);
            for element in &elements {
                let inline = element.get("style").unwrap_or_default();
                let found = of_element(file, element)
                    .into_iter()
                    .chain(of_style(inline))
                    .chain(of_style(&element.style));
                addresses.extend(found.map(|address| (file.clone(), address)));
            }
        } else {
            addresses.extend(of_style(&text).map(|address| (file.clone(), address)));
        }
    }
    let mut report = Report::default();
    for (file, address) in addresses {
        let Some((path, anchor)) = local(&file, &address) else {
            continue;
        };
        report.followed += 1;
        if let Err(reason) = built.follow(&path, &anchor) {
            report
                .problems
                .push(format!("{file}: `{address}` {reason}"));
        }
    }
    report.problems.sort();
    report.problems.dedup();
    Ok(report)
}

fn has_ending(file: &str, ending: &str) -> bool {
    Path::new(file).extension().is_some_and(|e| e == ending)
}

/// The addresses an element asks for or leads to.
fn of_element(file: &str, element: &Element) -> Vec<String> {
    let names_itself =
        element.get("rel") == Some("canonical") || element.get("property") == Some("og:url");
    if file == NOT_FOUND && names_itself {
        return Vec::new();
    }
    let mut found: Vec<String> = ["href", "src", "poster"]
        .iter()
        .filter_map(|name| element.get(name))
        .map(str::to_owned)
        .collect();
    if let Some(set) = element.get("srcset") {
        let each = set
            .split(',')
            .filter_map(|one| one.split_whitespace().next());
        found.extend(each.map(str::to_owned));
    }
    // The pictures other sites show for a link.
    if element.name == "meta" {
        let content = element.get("content").unwrap_or_default();
        if content.starts_with(ORIGIN) {
            found.push(content.to_owned());
        }
    }
    found
}

/// The addresses of `url(…)` in a style.
fn of_style(style: &str) -> impl Iterator<Item = String> {
    style.split("url(").skip(1).filter_map(|rest| {
        let address = rest.split_once(')')?.0.trim().trim_matches(['"', '\'']);
        Some(address.to_owned())
    })
}

/// The path on the server and the anchor of an address of the site itself,
/// seen from `file`; nothing for an address elsewhere.
fn local(file: &str, address: &str) -> Option<(String, String)> {
    let address = address.trim();
    let (address, own) = match address.strip_prefix(ORIGIN) {
        Some(path) => (path, true),
        None => (address, false),
    };
    // A scheme stands before the first `/`, `?` or `#`.
    let start = address.split(['/', '?', '#']).next().unwrap_or_default();
    if !own && (address.starts_with("//") || start.contains(':')) {
        return None;
    }
    let (address, anchor) = address.split_once('#').unwrap_or((address, ""));
    let path = address.split('?').next().unwrap_or_default();
    let here = format!("{BASE}{file}");
    let path = if own && path.is_empty() {
        "/".to_owned()
    } else if path.is_empty() {
        here
    } else {
        resolve(&here, &percent_decoded(path))
    };
    Some((path, percent_decoded(anchor)))
}

/// `path` as a browser reads it on the page at `here`.
fn resolve(here: &str, path: &str) -> String {
    let joined = if path.starts_with('/') {
        path.to_owned()
    } else {
        let directory = here.rsplit_once('/').map_or("", |(directory, _)| directory);
        format!("{directory}/{path}")
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in joined.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    let directory = joined.ends_with('/') || joined.ends_with("/.") || joined.ends_with("/..");
    let end = if directory && !parts.is_empty() {
        "/"
    } else {
        ""
    };
    format!("/{}{end}", parts.join("/"))
}

fn percent_decoded(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&first, after)) = rest.split_first() {
        let byte = after
            .get(..2)
            .filter(|_| first == b'%')
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        if let Some(byte) = byte {
            bytes.push(byte);
            rest = &after[2..];
        } else {
            bytes.push(first);
            rest = after;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

impl Built {
    /// Whether GitHub Pages would answer `path`, with that anchor in the answer.
    fn follow(&self, path: &str, anchor: &str) -> Result<(), String> {
        // The address of the site without its last `/` is redirected.
        let below = if BASE.strip_suffix('/') == Some(path) {
            ""
        } else {
            path.strip_prefix(BASE)
                .ok_or_else(|| format!("is outside the base path {BASE}"))?
        };
        let index = |directory: &str| format!("{directory}index.html");
        let candidates = if below.is_empty() || below.ends_with('/') {
            vec![index(below)]
        } else {
            vec![below.to_owned(), index(&format!("{below}/"))]
        };
        let file = candidates
            .iter()
            .find(|file| self.files.contains(*file))
            .ok_or("leads to nothing that was built")?;
        // `#top` leads to the top of any page.
        if anchor.is_empty() || anchor == "top" {
            return Ok(());
        }
        match self.anchors.get(file) {
            Some(anchors) if anchors.contains(anchor) => Ok(()),
            _ => Err(format!(
                "names the heading `#{anchor}`, which {file} does not have"
            )),
        }
    }
}

/// Every file below `dist`, by its path with `/`.
pub fn files(dist: &Path) -> Result<BTreeSet<String>, String> {
    let mut found = BTreeSet::new();
    let mut open = vec![dist.to_path_buf()];
    while let Some(directory) = open.pop() {
        let failed = |e: std::io::Error| format!("{}: {e}", directory.display());
        for entry in fs::read_dir(&directory).map_err(failed)? {
            let path = entry.map_err(failed)?.path();
            if path.is_dir() {
                open.push(path);
            } else if let Ok(below) = path.strip_prefix(dist) {
                let parts: Vec<_> = below.iter().map(|part| part.to_string_lossy()).collect();
                found.insert(parts.join("/"));
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests;
