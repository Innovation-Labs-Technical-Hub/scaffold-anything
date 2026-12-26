use std::fs;
use std::path::Path;

use super::*;

/// A built site with a home page and a page `install/`, plus `more`.
fn site(home: &str, more: &[(&str, &str)]) -> tempfile::TempDir {
    let dist = tempfile::tempdir().expect("a directory");
    write(dist.path(), "index.html", home);
    write(
        dist.path(),
        "install/index.html",
        r#"<h2 id="check-it">Check</h2>"#,
    );
    for (path, text) in more {
        write(dist.path(), path, text);
    }
    dist
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().expect("a parent")).expect("directories");
    fs::write(path, text).expect("a file");
}

fn problems(home: &str, more: &[(&str, &str)]) -> Vec<String> {
    check(site(home, more).path()).expect("a report").problems
}

/// The one problem of a home page with this element.
fn refused(element: &str) -> String {
    let mut found = problems(element, &[]);
    assert_eq!(found.len(), 1, "{element}: {found:?}");
    found.remove(0)
}

/// Scenario: documentation-site: Link to a missing page
#[test]
fn a_missing_page_or_file_is_named_with_the_page_that_links_to_it() {
    for (element, link) in [
        (r#"<a href="/scaffold-anything/gone/">x</a>"#, "gone/"),
        (r#"<a href="gone/">x</a>"#, "gone/"),
        (r#"<img src="/scaffold-anything/no.png">"#, "no.png"),
        (r#"<img srcset="/scaffold-anything/no.png 2x">"#, "no.png"),
        (
            r#"<link rel="stylesheet" href="/scaffold-anything/_astro/no.css">"#,
            "no.css",
        ),
        (
            r#"<script src="/scaffold-anything/_astro/no.js"></script>"#,
            "no.js",
        ),
        // GitHub Pages tells upper from lower case, also when this system does not.
        (r#"<a href="/scaffold-anything/Install/">x</a>"#, "Install/"),
    ] {
        let problem = refused(element);
        assert!(problem.starts_with("index.html: "), "{problem}");
        assert!(problem.contains(link), "{problem}");
    }
    let style = r#"a{background:url("/scaffold-anything/no.svg")}"#;
    let found = problems("", &[("_astro/a.css", style)]);
    assert!(
        found[0].starts_with("_astro/a.css: ") && found[0].contains("no.svg"),
        "{found:?}"
    );
}

/// Scenario: documentation-site: Link to a missing heading
#[test]
fn a_missing_heading_is_named_with_the_page_that_links_to_it() {
    for element in [
        r#"<a href="/scaffold-anything/install/#gone">x</a>"#,
        r#"<a href="install/#gone">x</a>"#,
        r##"<a href="#gone">x</a>"##,
        r#"<a href="/scaffold-anything/install#gone">x</a>"#,
    ] {
        let problem = refused(element);
        assert!(
            problem.contains("index.html: ") && problem.contains("#gone"),
            "{problem}"
        );
    }
}

/// Scenario: documentation-site: Link outside the base path
#[test]
fn an_address_without_the_base_path_is_refused() {
    for element in [
        r#"<a href="/install/">x</a>"#,
        r#"<a href="/">x</a>"#,
        r#"<a href="../install/">x</a>"#,
        r#"<a href="https://innovation-labs-technical-hub.github.io/install/">x</a>"#,
        r#"<a href="/scaffold-anything-old/install/">x</a>"#,
    ] {
        let problem = refused(element);
        assert!(
            problem.contains("index.html: ") && problem.contains("outside"),
            "{element}: {problem}"
        );
    }
}

/// Scenario: documentation-site: Link to a missing page
#[test]
fn an_address_in_a_style_of_a_page_is_followed_too() {
    for element in [
        r"<style>a{background:url(/scaffold-anything/no.svg)}</style>",
        r#"<p style="background:url('/scaffold-anything/no.svg')">x</p>"#,
    ] {
        let problem = refused(element);
        assert!(problem.contains("no.svg"), "{element}: {problem}");
    }
    // Text about a style is not one.
    assert_eq!(problems("<code>url(/no.svg)</code>", &[]), [""; 0]);
}

#[test]
fn what_is_there_passes_and_is_counted() {
    let home = r##"<!doctype html>
        <!-- <a href="/commented/"> -->
        <h1 id="_top">x</h1>
        <a href="#_top">x</a> <a href="/scaffold-anything/">x</a> <a href="/scaffold-anything">x</a>
        <a href="install/#check-it">x</a> <a href="/scaffold-anything/install?a=1&amp;b=2#check%2Dit">x</a>
        <a href="https://innovation-labs-technical-hub.github.io/scaffold-anything/install/">x</a>
        <a href="https://example.com/x">x</a> <a href="mailto:a@example.com">x</a>
        <img src="data:image/svg+xml,%3Csvg%3E">
        <script>const a = '<a href="/in-a-script/">';</script>"##;
    let report = check(site(home, &[]).path()).expect("a report");
    assert_eq!(report.problems, [""; 0]);
    assert_eq!(report.followed, 6);
}

#[test]
fn the_page_for_addresses_that_do_not_exist_has_no_address_of_its_own() {
    let address = "https://innovation-labs-technical-hub.github.io/scaffold-anything/404/";
    for own in [
        format!(r#"<link rel="canonical" href="{address}">"#),
        format!(r#"<meta property="og:url" content="{address}">"#),
    ] {
        assert_eq!(problems("", &[("404.html", &own)]), [""; 0], "{own}");
        // Any other page that names it is wrong.
        assert_eq!(problems(&own, &[]).len(), 1, "{own}");
    }
    // Its other links are followed like those of every page.
    let link = r#"<a href="/scaffold-anything/gone/">x</a>"#;
    assert_eq!(problems("", &[("404.html", link)]).len(), 1);
}
