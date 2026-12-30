use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use scaffold_compose::Engine;

use super::{build, catalog_pages, commands, first_steps, pages};
use crate::release::page::{CHECKS, RUNS};
use crate::release::unreleased::has_note;

/// The engine over the built-in sources with `from` replaced by `to` in `path`.
fn changed(path: &str, from: &str, to: &str) -> Engine {
    let mut sources = scaffold_sources::embedded();
    if !path.is_empty() {
        let file = sources.iter_mut().find(|file| file.path == path);
        let file = file.unwrap_or_else(|| panic!("no {path}"));
        let text = String::from_utf8(file.bytes.clone()).expect("text");
        assert!(text.contains(from), "no `{from}` in {path}");
        file.bytes = text.replacen(from, to, 1).into_bytes();
    }
    let engine = Engine::load(&sources, "1.0.0");
    engine.expect("sources that load").with_held_back()
}

fn built_in() -> Engine {
    changed("", "", "")
}

fn row<'a>(page: &'a str, start: &str) -> &'a str {
    let found = page.lines().find(|line| line.starts_with(start));
    found.unwrap_or_else(|| panic!("no row `{start}` in {page}"))
}

/// Scenario: documentation-site: Commands of the command
#[test]
fn the_commands_page_holds_every_help_and_exit_code_as_scaffold() {
    let help = scaffold_cli::help_of_every_command();
    let names: Vec<&str> = help.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["scaffold", "scaffold new", "scaffold doctor"]);
    let page = commands::page(&help, &scaffold_cli::exit_codes());
    for part in [
        "## scaffold new",
        "Usage: scaffold new [OPTIONS] [DIRECTORY]",
        "Usage: scaffold doctor [DIRECTORY]",
        "--answers <FILE>",
        "--dry-run",
        "--default",
        "--version",
        "| `0` |",
        "| `1` |",
        "| `2` |",
        "| `3` |",
        "| `130` |",
    ] {
        assert!(page.contains(part), "no `{part}` in {page}");
    }
    assert!(!page.contains("scaffold.exe"), "{page}");
    // Whatever the command says goes on the page.
    let new = [("scaffold new".to_owned(), "--new-option".to_owned())];
    assert!(commands::page(&new, &[]).contains("--new-option"));
}

/// Scenario: documentation-site: Questions of the catalog
#[test]
fn the_questions_page_follows_the_catalog() {
    let page = catalog_pages::questions(&built_in()).expect("a page");
    for question in &built_in().catalog().questions {
        let key = question.key(question.each.as_ref().map(|_| "api"));
        assert!(page.contains(&format!("Key: `{key}`")), "no `{key}`");
    }
    let web = row(&page, "| `web` |");
    assert!(web.contains("| Web | yes | `backend` |"), "{web}");
    let apache = row(&page, "| `apache-2.0` |");
    assert!(apache.contains("| Apache License 2.0 |  |  |"), "{apache}");
    assert!(row(&page, "| `mit` |").contains("| yes |"), "{page}");
    assert!(page.contains("Asked when `platforms` includes `backend`."));
    assert!(page.contains("Asked when `service.api.language` is `ts`."));
    let engine = changed(
        "catalog/messages/en.toml",
        "An app for the browser, with sign-in.",
        "A changed reason.",
    );
    let page = catalog_pages::questions(&engine).expect("a page");
    assert!(row(&page, "| `web` |").contains("A changed reason."));
}

/// Scenario: documentation-site: Combinations of the catalog
#[test]
fn the_combinations_page_follows_the_matrix() {
    let page = catalog_pages::combinations(&built_in()).expect("a page");
    let defaults = row(&page, "| `defaults` |");
    for part in ["platforms = backend, web", "Node.js ", "Bun ", "| yes |"] {
        assert!(defaults.contains(part), "no `{part}` in {defaults}");
    }
    assert!(row(&page, "| `desktop` |").contains("Go "), "{page}");
    let engine = changed(
        "catalog/matrix.toml",
        "id = \"tenants\"",
        "id = \"renamed\"",
    );
    let page = catalog_pages::combinations(&engine).expect("a page");
    assert!(row(&page, "| `renamed` |").contains("tenancy = shared-schema"));
}

/// Scenario: documentation-site: Versions of the catalog
#[test]
fn the_versions_page_follows_the_pins() {
    let engine = built_in();
    let page = catalog_pages::versions(&engine);
    let pins = &engine.catalog().versions.pins;
    let rows = page.lines().filter(|line| line.starts_with("| `"));
    assert_eq!(rows.count(), pins.len());
    let go = row(&page, "| `golangci-lint` |");
    assert!(go.contains("| GPL-3.0 |") && go.contains("Nothing of it is linked"));
    assert!(page.contains("Only for `stack.mobile.ts.expo`"), "{page}");
    // Only the license, because the modules have to name the same version.
    let engine = changed(
        "catalog/versions.toml",
        "id = \"tool:node\"\nversion = \"24.23.0\"\nlicense = \"MIT\"",
        "id = \"tool:node\"\nversion = \"24.23.0\"\nlicense = \"ISC\"",
    );
    let page = catalog_pages::versions(&engine);
    assert!(row(&page, "| `node` |").contains("| `24.23.0` | ISC |"));
}

/// Scenario: documentation-site: Settings of a generated project
#[test]
fn the_settings_page_follows_the_modules() {
    let readme = "services/api/README.md";
    let settings = first_steps::settings(&built_in(), readme).expect("settings");
    assert!(settings.contains("| `DATABASE_URL` |"), "{settings}");
    assert!(settings.contains("`shop://`"), "{settings}");
    assert!(!settings.contains("sample"), "{settings}");
    assert!(!settings.contains("## "), "{settings}");
    let only_table = |part: &str| part.lines().all(|line| line.starts_with('|'));
    assert!(only_table(&settings), "{settings}");
    let web = first_steps::settings(&built_in(), "apps/web/README.md").expect("settings");
    assert!(web.contains("| `API_ORIGIN` |"), "{web}");
    assert!(only_table(&web), "{web}");
    let engine = changed(
        "modules/stack/service/ts/hono/files/README.md",
        "`MAIL_FROM`",
        "`NEW_SETTING`",
    );
    let settings = first_steps::settings(&engine, readme).expect("settings");
    assert!(settings.contains("NEW_SETTING"), "{settings}");
    // A page without its table is not written.
    let engine = changed(
        "modules/stack/service/ts/hono/files/README.md",
        "## Settings",
        "## Configuration",
    );
    assert!(first_steps::settings(&engine, readme).is_err());
}

/// Scenario: documentation-site: Commands of a download
#[test]
fn the_download_part_shows_the_commands_of_the_release() {
    let part = first_steps::download(&CHECKS, &RUNS, "1.0.0");
    let unsigned = part.find("not signed or notarised").expect("said");
    assert!(unsigned < part.find("sha256sum").expect("a command"));
    for (_, command) in CHECKS {
        let command = command.replace("FILE", "scaffold-1.0.0-x86_64-pc-windows-msvc.zip");
        assert!(part.contains(&command), "no `{command}` in {part}");
    }
    for (_, unpack, run) in RUNS {
        for command in [unpack, run] {
            let target = if command.contains("scaffold.exe") || command.contains("Expand") {
                "scaffold-1.0.0-x86_64-pc-windows-msvc"
            } else {
                "scaffold-1.0.0-x86_64-unknown-linux-musl"
            };
            assert!(part.contains(&command.replace("NAME", target)), "{part}");
        }
    }
    assert!(part.contains("scaffold-1.0.0-aarch64-apple-darwin.tar.gz"));
    let changed = [("Linux", "sha512sum --check SHA512SUMS")];
    let part = first_steps::download(&changed, &RUNS, "1.0.0");
    assert!(part.contains("sha512sum --check SHA512SUMS"), "{part}");
}

/// Scenario: documentation-site: Held-back option
#[test]
fn a_held_back_option_is_shown_only_as_not_offered_with_its_reason() {
    // The built-in catalog holds nothing back, so the test does.
    let engine = changed(
        "catalog/options.toml",
        "value = \"mobile\"\n",
        "value = \"mobile\"\nheld_back = \"A reason of the test.\"\n",
    );
    let reason = "A reason of the test.";
    let home = catalog_pages::held_back(&engine);
    assert!(home.contains("`mobile`") && home.contains(reason), "{home}");
    assert!(!home.contains("`backend`"), "{home}");
    let questions = catalog_pages::questions(&engine).expect("a page");
    let mobile = row(&questions, "| `mobile` |");
    assert!(mobile.contains("Not offered yet:") && mobile.contains(reason));
    assert!(!row(&questions, "| `web` |").contains("Not offered"));
    let section = |key: &str| {
        let key = format!("Key: `{key}`");
        let found = questions.split("\n## ").find(|part| part.contains(&key));
        found.unwrap_or_else(|| panic!("no {key}")).to_owned()
    };
    let mobile = section("mobile.framework");
    assert!(
        mobile.contains("**Not offered yet:** A reason of the test."),
        "{mobile}"
    );
    assert!(!section("desktop.framework").contains("Not offered"));
    let everything = catalog_pages::held_back(&built_in());
    assert_eq!(everything, "Every option of the catalog is offered.\n");
    assert!(
        !section("web.framework").contains("Not offered"),
        "{questions}"
    );
    let combinations = catalog_pages::combinations(&engine).expect("a page");
    let mobile = row(&combinations, "| `mobile` |");
    assert!(mobile.contains("| not yet.") && mobile.contains(reason));
}

/// A directory like `docs/`, holding the hand-written pages of this one.
fn copy_of_the_pages() -> (tempfile::TempDir, Vec<String>) {
    let docs = tempfile::tempdir().expect("a directory");
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/pages");
    let pages = super::links::files(&from).expect("pages");
    for name in &pages {
        let text = fs::read_to_string(from.join(name)).expect("a page");
        page(docs.path(), &format!("pages/{name}"), &text);
    }
    (docs, pages.into_iter().collect())
}

/// Scenario: documentation-site: Site built by the check
#[test]
fn the_check_has_the_step_and_it_writes_every_page_anew() {
    assert!(crate::CHECKS.iter().any(|(name, _)| *name == "docs"));
    let (docs, pages) = copy_of_the_pages();
    page(
        docs.path(),
        "src/content/docs/gone.md",
        "from an earlier run",
    );
    let written = super::write(docs.path(), "1.0.0").expect("pages");
    assert_eq!(written, pages);
    let content = docs.path().join("src/content/docs");
    let found = super::links::files(&content).expect("written");
    assert_eq!(found.into_iter().collect::<Vec<_>>(), pages);
}

#[test]
fn a_file_that_is_no_page_is_not_read_as_one() {
    let (docs, pages) = copy_of_the_pages();
    // What a file manager leaves behind is no text.
    fs::write(docs.path().join("pages/.DS_Store"), [0, 159, 146, 150]).expect("a file");
    page(
        docs.path(),
        "pages/start/notes.txt",
        "<!-- generated: none -->",
    );
    assert_eq!(super::write(docs.path(), "1.0.0").expect("pages"), pages);
}

#[test]
fn generated_parts_go_where_their_marker_stands() {
    let sources = vec![(
        "index.md".to_owned(),
        "a\n<!-- generated: x -->\nb\n".to_owned(),
    )];
    let parts = BTreeMap::from([("x", "made\n".to_owned())]);
    let filled = pages::fill(&sources, &parts).expect("pages");
    assert_eq!(filled, [("index.md".to_owned(), "a\nmade\nb\n".to_owned())]);
    let unknown = BTreeMap::from([("y", String::new())]);
    let error = pages::fill(&sources, &unknown).expect_err("an unknown marker");
    assert!(error.contains("index.md") && error.contains('x'), "{error}");
    // A part no page shows would be left out without a word.
    let more = BTreeMap::from([("x", String::new()), ("z", String::new())]);
    let error = pages::fill(&sources, &more).expect_err("an unused part");
    assert!(error.contains('z'), "{error}");
    let inline = vec![(
        "a.md".to_owned(),
        "see <!-- generated: x --> here\n".to_owned(),
    )];
    let error = pages::fill(&inline, &parts).expect_err("a marker inside a line");
    assert!(error.contains("a.md"), "{error}");
}

fn page(dist: &Path, path: &str, text: &str) {
    let path = dist.join(path);
    fs::create_dir_all(path.parent().expect("a parent")).expect("directories");
    fs::write(path, text).expect("a file");
}

/// Scenario: documentation-site: Nothing was built
#[test]
fn a_build_that_did_not_happen_is_not_a_pass() {
    let docs = tempfile::tempdir().expect("a directory");
    let error = build::astro(docs.path()).expect_err("no packages");
    assert!(
        error.contains("npm ci --ignore-scripts --prefix docs"),
        "{error}"
    );

    let dist = tempfile::tempdir().expect("a directory");
    let pages = ["index.md".to_owned(), "start/install.md".to_owned()];
    let version = r#"<a href="https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/releases/tag/v1.0.0">v</a>"#;
    let complete = || build::complete(dist.path(), &pages, "1.0.0");
    assert!(complete().expect_err("nothing").contains("index.html"));
    page(dist.path(), "index.html", version);
    let error = complete().expect_err("a page is missing");
    assert!(error.contains("start/install/index.html"), "{error}");
    page(dist.path(), "start/install/index.html", version);
    let error = complete().expect_err("no search");
    assert!(error.contains("pagefind"), "{error}");
    page(dist.path(), "pagefind/pagefind.js", "x");
    page(dist.path(), "pagefind/pagefind-entry.json", "{}");
    assert!(complete().is_err(), "an index without pages");
    page(dist.path(), "pagefind/fragment/en_1.pf_fragment", "x");
    complete().expect("complete");
}

/// Scenario: documentation-site: Version on every page
#[test]
fn a_page_that_does_not_name_the_release_is_refused() {
    let dist = tempfile::tempdir().expect("a directory");
    let version = r#"<a href="https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/releases/tag/v1.0.0">v</a>"#;
    page(dist.path(), "index.html", version);
    page(dist.path(), "other/index.html", "<p>no version</p>");
    page(dist.path(), "pagefind/pagefind.js", "x");
    page(dist.path(), "pagefind/fragment/en_1.pf_fragment", "x");
    let error = build::complete(dist.path(), &["index.md".to_owned()], "1.0.0");
    let error = error.expect_err("a page without the version");
    assert!(error.contains("other/index.html"), "{error}");
}

#[test]
fn a_problem_is_named_by_the_page_it_was_written_in() {
    let pages = ["index.md".to_owned(), "start/install.md".to_owned()];
    let problems = [
        "start/install/index.html: `x/` leads nowhere".to_owned(),
        "_astro/a.css: `y` leads nowhere".to_owned(),
    ];
    assert_eq!(
        super::named(&problems, &pages),
        [
            "docs/pages/start/install.md: `x/` leads nowhere",
            "_astro/a.css: `y` leads nowhere",
        ]
    );
}

#[test]
fn the_layout_page_names_only_what_a_new_project_holds() {
    let engine = built_in();
    let top = first_steps::top_level(&engine).expect("a tree");
    let golden = include_str!("../../../golden/templates-defaults.txt");
    let layout = include_str!("../../../docs/pages/reference/layout.md");
    let paths: Vec<&str> = layout
        .lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .filter_map(|line| line.split(" | ").next())
        .flat_map(|cell| cell.split('`'))
        .filter(|part| part.len() > 2)
        .collect();
    assert!(paths.contains(&"apps/web/"), "{paths:?}");
    for path in paths {
        let held = golden
            .lines()
            .filter_map(|line| line.strip_prefix("==> "))
            .any(|line| line.starts_with(path));
        assert!(held || top.contains(path), "a new project has no {path}");
    }
}

/// Scenario: release: Note in a text that a page is generated from
#[test]
fn no_generated_part_has_the_note_about_the_next_release() {
    // Nobody could take it out of the page by hand.
    let parts = super::parts("1.0.0").expect("the parts");
    let noted: Vec<_> = parts.iter().filter(|(_, text)| has_note(text)).collect();
    assert!(noted.is_empty(), "{noted:?}");
}
