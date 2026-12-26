//! Runs the site builder and makes sure that it built the whole site.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::links;
use crate::{locks, tools};

/// Builds the site in `docs` anew.
pub fn astro(docs: &Path) -> Result<(), String> {
    let astro = docs.join("node_modules/astro/bin/astro.mjs");
    if !astro.is_file() {
        return Err("the packages of the site are not installed: run `npm ci --ignore-scripts --prefix docs` once at the root".into());
    }
    // What an earlier build left must not pass for what this one built.
    for left in ["dist", ".astro", "node_modules/.astro"] {
        locks::remove(&docs.join(left))?;
    }
    let mut command = Command::new("node");
    command.arg(&astro).arg("build");
    command.env("ASTRO_TELEMETRY_DISABLED", "1");
    tools::run(docs, command)
}

/// The file a page of the site is built into.
pub fn built_as(page: &str) -> String {
    let name = page.rsplit_once('.').map_or(page, |(name, _)| name);
    if name == "index" || name.ends_with("/index") {
        format!("{name}.html")
    } else {
        format!("{name}/index.html")
    }
}

/// Fails unless `dist` holds every page of `pages`, a search index, and on
/// every page the link to the release of `version`.
pub fn complete(dist: &Path, pages: &[String], version: &str) -> Result<(), String> {
    let built = links::files(dist).unwrap_or_default();
    for page in pages {
        let file = built_as(page);
        if !built.contains(&file) {
            return Err(format!("the build made no {file} for the page {page}"));
        }
    }
    let indexed = built.iter().any(|f| f.starts_with("pagefind/fragment/"));
    if !built.contains("pagefind/pagefind.js") || !indexed {
        return Err("the build made no search index in pagefind/".into());
    }
    let release = format!("{}/releases/tag/v{version}\"", env!("CARGO_PKG_REPOSITORY"));
    let is_page = |file: &&String| Path::new(file).extension().is_some_and(|e| e == "html");
    for file in built.iter().filter(is_page) {
        let text = fs::read_to_string(dist.join(file)).map_err(|e| format!("{file}: {e}"))?;
        if !text.contains(&release) {
            return Err(format!("{file} does not link to the release of {version}"));
        }
    }
    Ok(())
}
