use super::*;
use crate::release::page;

fn notes() -> String {
    page::notes("1.0.0").expect("the built-in catalog")
}

fn section(title: &str) -> String {
    let page = notes();
    let (_, rest) = page
        .split_once(&format!("\n## {title}\n"))
        .unwrap_or_else(|| panic!("no `{title}` in {page}"));
    rest.split("\n## ").next().unwrap_or(rest).to_owned()
}

/// Scenario: release: Stopped by Windows
#[test]
fn the_page_says_what_microsoft_says_about_an_unsigned_program() {
    let said = section(WINDOWS_TITLE).replace('\n', " ");
    for part in [
        "This has not been tried",
        "SmartScreen",
        "\"Windows protected your PC\"",
        "Run anyway",
        "Only do that for a download whose check said `True`.",
        "Smart App Control",
        "https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation",
        "https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions",
        "Leave it on",
    ] {
        assert!(said.contains(part), "no `{part}` in {said}");
    }
    for part in ["turn it off", "turn off", "disable"] {
        assert!(!said.to_lowercase().contains(part), "`{part}` in {said}");
    }
}

/// Scenario: release: Tools before a project
#[test]
fn the_page_names_the_tools_of_each_offered_combination() {
    let said = section(TOOLS_TITLE);
    // The versions from the files of the modules that put them in a project.
    let version = |mise: &str, tool: &str| {
        let line = mise.lines().find_map(|line| line.strip_prefix(tool));
        line.expect("a version")
            .trim_matches([' ', '=', '"'])
            .to_owned()
    };
    let base = include_str!("../../../../modules/base/contrib/mise.toml");
    let ts = include_str!("../../../../modules/ecosystem/ts/contrib/mise.toml");
    let node = format!("Node.js {}", version(base, "node "));
    let bun = format!("Bun {}", version(ts, "bun "));
    let go = include_str!("../../../../modules/ecosystem/go/contrib/mise.toml");
    let lint = format!("golangci-lint {}", version(go, "golangci-lint "));
    let go = format!("Go {}", version(go, "go "));
    let docker = "Docker with Compose 2.24 or newer";
    for row in [
        format!("| `back-end`, `defaults`, `mobile`, `tenants` | {node}, {bun}, {docker} |"),
        format!("| `apps-tenants`, `desktop` | {node}, {bun}, {go}, {lint}, {docker} |"),
        format!("| `apache`, `baseline`, `proprietary` | {node} |"),
    ] {
        assert!(said.lines().any(|line| line == row), "no `{row}` in {said}");
    }
    let flat = said.replace('\n', " ");
    for part in ["`apps/mobile/README.md`", "`apps/desktop/README.md`"] {
        assert!(flat.contains(part), "no `{part}` in {said}");
    }
}

/// Scenario: release: Answers files on the page
#[test]
fn the_page_gives_a_command_for_each_offered_combination() {
    let said = section(CREATE_TITLE);
    let offered = notes().lines().filter(|l| l.ends_with("| yes |")).count();
    let commands = said
        .lines()
        .filter(|line| line.starts_with("scaffold new "));
    assert_eq!(commands.count(), offered, "{said}");
    for part in [
        "scaffold new shop-defaults --default",
        "Save as `tenants.toml`, for `tenants`:\n\n```toml\nschema = 1\n\n[service.api]\ntenancy = \"shared-schema\"\n```",
        "scaffold new shop-tenants --answers tenants.toml",
    ] {
        assert!(said.contains(part), "no `{part}` in {said}");
    }
}

/// Scenario: release: README agrees with the page
/// Scenario: release: What was not tried with the apps
#[test]
fn the_readme_says_what_the_page_says() {
    let readme = include_str!("../../../../README.md").replace("\r\n", "\n");
    for (title, text) in [
        (WINDOWS_TITLE, WINDOWS.to_owned()),
        (NOT_TRIED_TITLE, NOT_TRIED.to_owned()),
        (TOOLS_TITLE, needs().expect("the built-in catalog")),
        (CREATE_TITLE, creation().expect("the built-in catalog")),
    ] {
        let part = format!("\n### {title}\n\n{text}");
        assert!(readme.contains(&part), "README.md lacks:{part}");
        assert!(
            notes().contains(&format!("\n## {title}\n\n{text}")),
            "{title}"
        );
    }
}
