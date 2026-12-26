//! What a reader does with the documentation site, in a real browser.
//! `cargo xtask docs browser` builds the site and runs these.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn built() -> PathBuf {
    PathBuf::from(std::env::var_os("SCAFFOLD_SITE").expect("set by the task"))
}

/// Runs the checks `only` on a built site: whether they passed, and all they said.
fn check(site: &Path, only: &str, searches: Option<&str>) -> (bool, String) {
    let ran = Command::new("node")
        .arg("checks/browser.mjs")
        .arg(site)
        .arg(only)
        .current_dir(repository().join("docs"))
        .envs(searches.map(|searches| ("SITE_SEARCHES", searches)))
        .output()
        .expect("node runs");
    let said = [ran.stdout, ran.stderr].concat();
    let said = String::from_utf8_lossy(&said).into_owned();
    // Past the capture of the test, so that the log of CI shows what was read.
    writeln!(std::io::stdout(), "{said}").expect("the terminal");
    (ran.status.success(), said)
}

/// The hand-written pages and the one for an address that leads nowhere.
fn pages() -> usize {
    let mut open = vec![repository().join("docs/pages")];
    let mut pages = 1;
    while let Some(path) = open.pop() {
        if path.is_dir() {
            let entries = fs::read_dir(path).expect("the pages");
            open.extend(entries.map(|entry| entry.expect("a page").path()));
        } else if path.extension().is_some_and(|e| e == "md") {
            pages += 1;
        }
    }
    pages
}

/// Scenario: documentation-site: Requests of every page
/// Scenario: documentation-site: Narrow screen
#[test]
#[ignore = "needs the built site and a browser"]
fn every_page_is_read_narrow_and_wide_in_light_and_dark() {
    let (passed, said) = check(&built(), "pages", None);
    assert!(passed, "{said}");
    let pages = pages();
    let all = format!("pages: {pages}, views checked: {},", pages * 4);
    assert!(said.contains(&all), "not every page: {said}");
    // In light and in dark, every page but the one for a wrong address.
    let menus = format!("menus opened: {},", (pages - 1) * 2);
    assert!(said.contains(&menus), "not every menu: {said}");
}

/// Scenario: documentation-site: Search
#[test]
#[ignore = "needs the built site and a browser"]
fn a_search_finds_its_page_among_the_first_five() {
    let (passed, said) = check(&built(), "search", None);
    assert!(passed, "{said}");
    for query in ["answers", "tenancy", "exit code"] {
        assert_eq!(said.matches(&format!("search \"{query}\" at")).count(), 2);
    }
    let (passed, said) = check(&built(), "search", Some("tenancy=help/report/"));
    let missed = said.contains("help/report/ is not among");
    assert!(!passed && missed, "{said}");
}

/// Scenario: documentation-site: Keyboard only
#[test]
#[ignore = "needs the built site and a browser"]
fn the_keyboard_reaches_the_questions_and_is_never_lost() {
    let (passed, said) = check(&built(), "keyboard,journeys", None);
    assert!(passed, "{said}");
    let walked = format!("keyboard: {} pages at two widths", pages());
    assert!(said.contains(&walked), "not every page: {said}");
    // Menu and search, at two widths, in light and dark.
    assert!(said.contains("keyboard to page: 8 ways"), "{said}");
}

/// A site of one page with `body`.
fn site(body: &str) -> tempfile::TempDir {
    let site = tempfile::tempdir().expect("a directory");
    let page = format!(
        "<!doctype html><meta charset=\"utf-8\"><title>t</title>\
         <meta name=\"viewport\" content=\"width=device-width\">\
         <link rel=\"icon\" href=\"data:,\">{body}"
    );
    fs::write(site.path().join("index.html"), page).expect("a page");
    site
}

/// Scenario: documentation-site: A fault a reader would meet
#[test]
#[ignore = "needs a browser"]
fn each_fault_a_reader_would_meet_is_named() {
    let link = "<a href=\"/scaffold-anything/\">home</a>";
    let good = format!("<main>{link}</main>");
    let (passed, said) = check(site(&good).path(), "pages,keyboard", None);
    assert!(passed, "{said}");
    let wide = "<main><div style=\"width:800px\">wide</div></main>";
    let cut = "<main><div style=\"width:40px;overflow:hidden;white-space:nowrap\">\
               a long line of text</div></main>";
    let held = "<button onkeydown=\"event.preventDefault()\">held</button>";
    let faults = [
        ("pages", wide.to_owned(), "the page scrolls sideways"),
        ("pages", cut.to_owned(), "text is cut off"),
        ("pages", format!("{good}<main></main>"), "2 main landmarks"),
        (
            "pages",
            format!("{good}<nav id=\"starlight__sidebar\" hidden></nav>"),
            "there is no menu button",
        ),
        (
            "pages",
            format!("{good}<nav id=\"starlight__sidebar\" hidden></nav><button>Menu</button>"),
            "the menu does not open",
        ),
        (
            "pages",
            format!("{good}<script>fetch('/scaffold-anything/x.json')</script>"),
            "404 for",
        ),
        (
            "pages",
            format!("{good}<script>fetch('/elsewhere')</script>"),
            "a request leaves the base path",
        ),
        (
            "keyboard",
            format!("<style>a:focus-visible{{outline:none}}</style>{good}"),
            "the focus cannot be seen",
        ),
        (
            "keyboard",
            format!("<main>{link}{held}</main>"),
            "the focus is trapped",
        ),
        // Held by the first element, the walk never leaves it.
        (
            "keyboard",
            format!("<main>{held}{link}{link}</main>"),
            "the keyboard does not reach",
        ),
        // A shadow that is there anyway says nothing about the focus.
        (
            "keyboard",
            format!(
                "<style>a{{box-shadow:0 0 0 2px red}}a:focus-visible{{outline:none}}</style>{good}"
            ),
            "the focus cannot be seen",
        ),
    ];
    for (only, body, fault) in faults {
        let (passed, said) = check(site(&body).path(), only, None);
        assert!(!passed && said.contains(fault), "no `{fault}`: {said}");
    }
    let empty = tempfile::tempdir().expect("a directory");
    let (passed, said) = check(empty.path(), "pages", None);
    assert!(!passed && said.contains("no page in"), "{said}");
}
