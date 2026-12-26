//! Puts the generated parts into the hand-written pages. A marker stands on a
//! line of its own: `<!-- generated: name -->`.

use std::collections::{BTreeMap, BTreeSet};

const START: &str = "<!-- generated:";

/// Every page of `sources`, by its path and text, with each marker replaced.
/// Every part has to be shown by a page.
pub fn fill(
    sources: &[(String, String)],
    parts: &BTreeMap<&str, String>,
) -> Result<Vec<(String, String)>, String> {
    let mut used = BTreeSet::new();
    let mut pages = Vec::new();
    for (path, source) in sources {
        let mut page = String::new();
        for line in source.lines() {
            if !line.contains(START) {
                page.push_str(line);
                page.push('\n');
                continue;
            }
            let name = line
                .strip_prefix(START)
                .and_then(|rest| rest.strip_suffix("-->"))
                .map(str::trim)
                .ok_or_else(|| format!("{path}: a marker stands on a line of its own: {line}"))?;
            let part = parts
                .get(name)
                .ok_or_else(|| format!("{path}: nothing generates `{name}`"))?;
            used.insert(name);
            page.push_str(part);
        }
        pages.push((path.clone(), page));
    }
    let unused: Vec<&str> = parts
        .keys()
        .filter(|name| !used.contains(*name))
        .copied()
        .collect();
    if unused.is_empty() {
        Ok(pages)
    } else {
        Err(format!("no page shows: {}", unused.join(", ")))
    }
}
