//! The pages send readers to files of this repository; each has to be there,
//! with the heading a link names.

use std::fs;
use std::path::Path;

#[cfg(test)]
mod tests;

/// Checks the links of the pages, by path and text, into the tree at `root`.
pub fn check(root: &Path, pages: &[(String, String)]) -> Result<(), Vec<String>> {
    let start = format!("{}/blob/main/", env!("CARGO_PKG_REPOSITORY"));
    let mut problems = Vec::new();
    for (page, text) in pages {
        for rest in text.split(&start).skip(1) {
            let end = rest.find([')', '>', ' ', '\n']).unwrap_or(rest.len());
            let address = &rest[..end];
            let (file, heading) = address.split_once('#').unwrap_or((address, ""));
            if !is_there(root, file, heading) {
                problems.push(format!(
                    "docs/pages/{page}: the repository has no `{address}`"
                ));
            }
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

/// The name GitHub gives the anchor of a heading.
fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

/// Whether the file is there, in exactly these letters, and has the heading.
fn is_there(root: &Path, file: &str, heading: &str) -> bool {
    // A system that ignores the case of letters would find the file anyway.
    let mut directory = root.to_path_buf();
    for part in file.split('/') {
        let listed = fs::read_dir(&directory)
            .is_ok_and(|entries| entries.flatten().any(|entry| entry.file_name() == part));
        if !listed {
            return false;
        }
        directory.push(part);
    }
    heading.is_empty()
        || fs::read_to_string(&directory).is_ok_and(|text| {
            let mut headings = text.lines().filter(|line| line.starts_with('#'));
            headings.any(|line| anchor(line.trim_start_matches('#').trim()) == heading)
        })
}
