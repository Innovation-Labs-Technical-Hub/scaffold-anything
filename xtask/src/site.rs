//! The documentation site: writes the pages that come from the sources, builds
//! the site in `docs/` and checks what was built.

mod build;
mod catalog_pages;
mod commands;
mod first_steps;
#[cfg(test)]
mod guide_tests;
mod html;
mod links;
mod messages;
mod pages;
#[cfg(test)]
mod publishing;
mod repository;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use scaffold_compose::Engine;

use crate::release::{self, first_use, page};
use crate::{locks, tools};

/// The texts of the command line.
const MESSAGES: &str = include_str!("../../crates/cli/src/messages/en.toml");

/// Writes, builds and checks the site.
pub fn run(root: &Path) -> Result<(), String> {
    let docs = root.join("docs");
    let version = env!("CARGO_PKG_VERSION");
    let pages = write(&docs, version)?;
    build::astro(&docs)?;
    repository::check(root, &sources(&docs)?).map_err(|problems| problems.join("\n"))?;
    let dist = docs.join("dist");
    build::complete(&dist, &pages, version)?;
    let report = links::check(&dist)?;
    if report.followed == 0 {
        return Err("no address was found in what was built".into());
    }
    if !report.problems.is_empty() {
        return Err(named(&report.problems, &pages).join("\n"));
    }
    println!(
        "{} pages built, {} addresses of the site followed",
        pages.len(),
        report.followed
    );
    Ok(())
}

/// Builds the site and lets a browser read it.
pub fn browser(root: &Path) -> Result<(), String> {
    run(root)?;
    let built = root.join("docs").join("dist");
    tools::ignored_tests(root, "docs_browser", ("SCAFFOLD_SITE", &built))
}

/// The problems with each built file under the name of the page it came from.
fn named(problems: &[String], pages: &[String]) -> Vec<String> {
    problems
        .iter()
        .map(|problem| {
            let source = pages.iter().find_map(|page| {
                let rest = problem.strip_prefix(&build::built_as(page))?;
                rest.strip_prefix(": ")
                    .map(|rest| format!("docs/pages/{page}: {rest}"))
            });
            source.unwrap_or_else(|| problem.clone())
        })
        .collect()
}

/// The hand-written pages, by path and text.
fn sources(docs: &Path) -> Result<Vec<(String, String)>, String> {
    let from = docs.join("pages");
    let mut sources = Vec::new();
    // Only pages: a file manager or an editor leaves other files beside them.
    let is_page = |file: &String| {
        let ending = Path::new(file).extension();
        ending.is_some_and(|e| e == "md" || e == "mdx")
    };
    for file in links::files(&from)?.into_iter().filter(is_page) {
        let path = from.join(&file);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        sources.push((file, text.replace("\r\n", "\n")));
    }
    if sources.is_empty() {
        return Err("docs/pages/ holds no page".into());
    }
    Ok(sources)
}

/// Writes the pages the site builder reads, and says which there are.
fn write(docs: &Path, version: &str) -> Result<Vec<String>, String> {
    let sources = sources(docs)?;
    messages::check(MESSAGES, &sources).map_err(|problems| problems.join("\n"))?;
    let filled = pages::fill(&sources, &parts(version)?)?;
    let to = docs.join("src/content/docs");
    locks::remove(&to)?;
    let release = format!("{}/releases/tag/v{version}", env!("CARGO_PKG_REPOSITORY"));
    let about = serde_json::json!({ "version": version, "release": release });
    let about = (
        docs.join("src/generated/version.json"),
        format!("{about}\n"),
    );
    let written = filled
        .iter()
        .map(|(file, text)| (to.join(file), text.clone()))
        .chain([about]);
    for (path, text) in written {
        let failed = |e: std::io::Error| format!("{}: {e}", path.display());
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(failed)?;
        }
        fs::write(&path, text).map_err(failed)?;
    }
    Ok(filled.into_iter().map(|(file, _)| file).collect())
}

/// Text shown as it stands.
fn code(text: &str) -> String {
    format!("```text\n{text}\n```\n")
}

/// What goes where a marker stands.
fn parts(version: &str) -> Result<BTreeMap<&'static str, String>, String> {
    let engine = Engine::load(&scaffold_sources::embedded(), version).map_err(|problems| {
        let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
        problems.join("\n")
    })?;
    // The pages also say what is not offered, and why.
    let engine = engine.with_held_back();
    let release = format!("{}/releases/tag/v{version}", env!("CARGO_PKG_REPOSITORY"));
    let warning = |title: &str, text: &str| format!("## {title}\n\n{text}");
    Ok(BTreeMap::from([
        ("release", format!("[release v{version}]({release})\n")),
        (
            "download",
            first_steps::download(&page::CHECKS, &page::RUNS, version),
        ),
        (
            "windows",
            warning(first_use::WINDOWS_TITLE, first_use::WINDOWS),
        ),
        ("macos", warning(first_use::MACOS_TITLE, first_use::MACOS)),
        ("created", first_steps::created(MESSAGES)?),
        ("tools", first_steps::tools(&engine)?),
        ("top-level", first_steps::top_level(&engine)?),
        (
            "commands",
            commands::page(
                &scaffold_cli::help_of_every_command(),
                &scaffold_cli::exit_codes(),
            ),
        ),
        ("questions", catalog_pages::questions(&engine)?),
        ("combinations", catalog_pages::combinations(&engine)?),
        ("versions", catalog_pages::versions(&engine)),
        ("creation", first_use::creation()?),
        ("tasks", code(crate::USAGE)),
        ("release-steps", code(release::USAGE)),
        ("held-back", catalog_pages::held_back(&engine)),
        (
            "service-settings",
            first_steps::settings(&engine, "services/api/README.md")?,
        ),
        (
            "web-settings",
            first_steps::settings(&engine, "apps/web/README.md")?,
        ),
    ]))
}
