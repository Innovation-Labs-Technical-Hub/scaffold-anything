//! What the page of a release says.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use scaffold_compose::Engine;
use scaffold_questions::Choices;

use crate::release::archive;
use crate::release::collect::SUMS;
use crate::release::{first_use, news};

/// The documented command that checks a download, by system. `FILE` stands for
/// the name of the archive.
pub const CHECKS: [(&str, &str); 3] = [
    ("Linux", "sha256sum --check --ignore-missing SHA256SUMS"),
    (
        "macOS",
        "shasum --algorithm 256 --check --ignore-missing SHA256SUMS",
    ),
    (
        "Windows (PowerShell)",
        r#"(Get-FileHash FILE).Hash -eq ((Select-String -SimpleMatch FILE SHA256SUMS).Line -split " ")[0]"#,
    ),
];

/// The documented commands that unpack an archive and run its command, by
/// system. `NAME` stands for the name of the archive without its ending, which
/// is also the directory it unpacks into.
pub const RUNS: [(&str, &str, &str); 2] = [
    (
        "Linux and macOS",
        "tar -xzf NAME.tar.gz",
        "./NAME/scaffold --version",
    ),
    (
        "Windows (PowerShell)",
        // Without the quotes, PowerShell reads `$name.zip` as a property.
        r#"Expand-Archive "NAME.zip" -DestinationPath ."#,
        r#"& "./NAME/scaffold.exe" --version"#,
    ),
];

/// The file of the notes, beside the archives.
pub const NOTES: &str = "notes.md";

/// The notes of the release of `version`.
pub fn notes(version: &str) -> Result<String, String> {
    let repository = env!("CARGO_PKG_REPOSITORY").trim_start_matches("https://github.com/");
    let example = archive::name("x86_64-pc-windows-msvc", version).1;
    let mut page = format!(
        "An early version for testers. Anything in it can change before the first full release.

{unsigned}

{news}## Download and check

Download the archive of your system and `{SUMS}` into one directory, then check the archive.
",
        unsigned = first_use::UNSIGNED,
        news = news::part(version),
    );
    for (system, command) in CHECKS {
        let shell = if system.contains("PowerShell") {
            "powershell"
        } else {
            "sh"
        };
        let command = command.replace("FILE", &example);
        let _ = write!(page, "\n{system}:\n\n```{shell}\n{command}\n```\n");
    }
    page.push_str(
        "
Linux and macOS say `OK` after the name of the archive; Windows says `True`.

## Unpack and run

The archive unpacks into a directory of its own name. The command in it is not on your `PATH`, so
run it by its path, with the name of your archive.
",
    );
    for (system, unpack, run) in RUNS {
        let (shell, target) = if system.contains("PowerShell") {
            ("powershell", "x86_64-pc-windows-msvc")
        } else {
            ("sh", "x86_64-unknown-linux-musl")
        };
        let name = archive::name(target, version).0;
        let commands = format!("{unpack}\n{run}").replace("NAME", &name);
        let _ = write!(page, "\n{system}:\n\n```{shell}\n{commands}\n```\n");
    }
    let _ = write!(
        page,
        "
## {windows_title}

{windows}
## {macos_title}

{macos}
The `.cdx.json` file beside an archive is its bill of materials in CycloneDX: the Rust libraries
in the command. It does not name what the toolchain links into the command: the Rust standard
library, musl and libunwind on Linux, and the Microsoft C runtime on Windows.
`MICROSOFT_RUNTIME_TERMS.txt` in a Windows archive holds the terms for the Microsoft code in the command.

Every file also has a build provenance attestation, which the GitHub CLI checks with
`gh attestation verify <file> --repo {repository}`.

## {tools_title}

{needs}
## {create_title}

{creation}
## {not_tried_title}

{not_tried}
## Tested combinations

The binary holds these combinations. CI creates and checks each before a release.
",
        windows_title = first_use::WINDOWS_TITLE,
        windows = first_use::WINDOWS,
        macos_title = first_use::MACOS_TITLE,
        macos = first_use::MACOS,
        tools_title = first_use::TOOLS_TITLE,
        needs = first_use::needs()?,
        create_title = first_use::CREATE_TITLE,
        creation = first_use::creation()?,
        not_tried_title = first_use::NOT_TRIED_TITLE,
        not_tried = first_use::NOT_TRIED,
    );
    let engine = Engine::load(&scaffold_sources::embedded(), version).map_err(|problems| {
        let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
        problems.join("\n")
    })?;
    let rows = rows(&engine.with_held_back())?;
    page.push_str(waiting(&rows));
    page.push_str("\n| Combination | Answers | Offered |\n| --- | --- | --- |\n");
    for Row {
        id,
        answers,
        offered,
        ..
    } in rows
    {
        let _ = writeln!(page, "| `{id}` | {answers} | {offered} |");
    }
    Ok(page)
}

/// What a release did not wait for, which there is only while something is not
/// offered.
fn waiting(rows: &[Row]) -> &'static str {
    if rows.iter().all(|row| row.offered == "yes") {
        return "";
    }
    "A release does not wait for the checks of the app of an option that is not offered yet, so nothing
here says that such an app works on its system.
"
}

/// What is said about a tested combination.
pub struct Row {
    pub id: String,
    pub answers: String,
    /// `yes`, or why not.
    pub offered: String,
    /// What the questions resolve its answers to.
    pub choices: Choices,
}

/// Every combination `engine` tests. It has to know the held-back options.
pub fn rows(engine: &Engine) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for (id, choices) in engine.combinations()? {
        let answered = engine.questions().resolve(&choices);
        let answered = answered.map_err(|error| format!("{id}: {error}"))?;
        let answers: Vec<String> = answered
            .iter()
            .map(|answer| {
                let values = answer.choice.values().join(", ");
                let values = if values.is_empty() { "none" } else { &values };
                format!("{} = {values}", answer.key)
            })
            .collect();
        let held: BTreeSet<String> = answered
            .iter()
            .flat_map(|answer| &answer.options)
            .filter_map(|option| {
                let reason = option.held_back.as_ref()?;
                Some(format!("`{}`: {reason}", option.value))
            })
            .collect();
        let offered = if held.is_empty() {
            "yes".to_owned()
        } else {
            let held: Vec<String> = held.into_iter().collect();
            format!("not yet. {}", held.join(" "))
        };
        rows.push(Row {
            id,
            answers: answers.join("; "),
            offered,
            choices: answered.into_iter().map(|a| (a.key, a.choice)).collect(),
        });
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: release: Tested combinations on the page
    #[test]
    fn the_page_names_every_combination_with_its_answers() {
        let page = notes("1.0.0").expect("the built-in catalog");
        let matrix = include_str!("../../../catalog/matrix.toml");
        let ids: Vec<&str> = matrix
            .lines()
            .filter_map(|line| line.strip_prefix("id = "))
            .map(|id| id.trim_matches('"'))
            .collect();
        assert_ne!(ids, [""; 0]);
        for id in ids {
            assert!(page.contains(&format!("| `{id}` |")), "no `{id}` in {page}");
        }
        let row = |id: &str| {
            let start = format!("| `{id}` |");
            page.lines()
                .find(|line| line.starts_with(&start))
                .expect("a row")
                .to_owned()
        };
        assert!(
            row("defaults").contains("platforms = backend, web"),
            "{page}"
        );
        assert!(row("defaults").ends_with("| yes |"), "{page}");
        for id in ["mobile", "desktop", "apps-tenants"] {
            assert!(row(id).ends_with("| yes |"), "{page}");
        }
        for (_, command) in CHECKS {
            let command = command.replace("FILE", "scaffold-1.0.0-x86_64-pc-windows-msvc.zip");
            assert!(page.contains(&command), "no `{command}` in {page}");
        }
    }

    /// Scenario: release: Download and check
    #[test]
    fn the_page_says_where_the_unpacked_command_is() {
        let page = notes("1.0.0").expect("the built-in catalog");
        for (system, unpack, run) in RUNS {
            let target = if system.contains("Windows") {
                "x86_64-pc-windows-msvc"
            } else {
                "x86_64-unknown-linux-musl"
            };
            let name = archive::name(target, "1.0.0").0;
            for command in [unpack, run] {
                let command = command.replace("NAME", &name);
                assert!(page.contains(&command), "no `{command}` in {page}");
            }
        }
    }

    /// The rows of the built-in catalog, with the mobile app held back again.
    fn rows_holding_the_mobile_app() -> Vec<Row> {
        let mut sources = scaffold_sources::embedded();
        let file = sources
            .iter_mut()
            .find(|file| file.path == "catalog/options.toml")
            .expect("the options");
        let text = String::from_utf8(file.bytes.clone()).expect("text");
        let value = "value = \"mobile\"\n";
        assert!(text.contains(value), "no mobile");
        file.bytes = text
            .replace(value, &format!("{value}held_back = \"Not proven.\"\n"))
            .into_bytes();
        let engine = Engine::load(&sources, "1.0.0").expect("sources that load");
        rows(&engine.with_held_back()).expect("rows")
    }

    /// Scenario: release: Nothing held back shown as proven
    #[test]
    fn the_page_says_that_held_back_apps_were_not_waited_for() {
        let said = "A release does not wait for the checks of the app of an option that is not offered yet";
        let waiting = waiting(&rows_holding_the_mobile_app());
        assert!(waiting.replace('\n', " ").contains(said), "{waiting}");
    }

    /// Scenario: release: Every option offered
    #[test]
    fn the_page_of_a_catalog_that_offers_everything_names_no_skipped_checks() {
        let page = notes("1.0.0").expect("the built-in catalog");
        for part in ["does not wait", "not offered yet", "| not yet."] {
            assert!(!page.contains(part), "`{part}` in {page}");
        }
    }

    /// Scenario: release: What was not tried with the apps
    #[test]
    fn the_page_says_what_was_not_tried_with_the_apps() {
        let page = notes("1.0.0").expect("the built-in catalog");
        let page = page.replace('\n', " ");
        for said in [
            "The iOS app was built and never opened, and no real phone was used.",
            "used by hand with an account on Windows; on Linux and macOS nobody signed in.",
        ] {
            assert!(page.contains(said), "no `{said}` in {page}");
        }
    }

    /// Scenario: release: Blocked on macOS
    #[test]
    fn the_page_says_what_to_do_when_macos_blocks_the_command() {
        let page = notes("1.0.0").expect("the built-in catalog");
        for part in [
            "## If macOS blocks the program",
            "This has not been tried on a Mac.",
            "Open Anyway",
            "https://support.apple.com/102445",
            "Only do that for a download whose check said `OK`.",
        ] {
            assert!(page.contains(part), "no `{part}` in {page}");
        }
    }

    /// Scenario: release: Parts missing from the bills
    #[test]
    fn the_page_says_what_the_bills_of_materials_do_not_name() {
        let page = notes("1.0.0").expect("the built-in catalog");
        let page = page.replace('\n', " ");
        let said = "It does not name what the toolchain links into the command: the Rust \
            standard library, musl and libunwind on Linux, and the Microsoft C runtime on \
            Windows.";
        assert!(page.contains(said), "no `{said}` in {page}");
    }

    /// Scenario: release: Terms named on the release page
    #[test]
    fn the_page_names_the_file_with_the_terms_for_the_microsoft_code() {
        let page = notes("1.0.0").expect("the built-in catalog");
        let said = "`MICROSOFT_RUNTIME_TERMS.txt` in a Windows archive holds the terms for the \
            Microsoft code in the command.";
        assert!(
            page.lines().any(|line| line == said),
            "no `{said}` in {page}"
        );
    }

    #[test]
    fn the_page_says_that_anything_can_change_before_the_first_full_release() {
        let page = notes("1.0.0").expect("the built-in catalog");
        let said = "Anything in it can change before the first full release.";
        assert!(page.contains(said), "no `{said}` in {page}");
    }

    #[test]
    fn the_readme_has_the_commands_of_the_page() {
        let readme = include_str!("../../../README.md");
        for (_, command) in CHECKS {
            let shown = command.replace("FILE", "$archive");
            assert!(readme.contains(&shown), "README.md has no `{shown}`");
        }
        for (_, unpack, run) in RUNS {
            for command in [unpack, run] {
                let shown = command.replace("NAME", "$name");
                assert!(readme.contains(&shown), "README.md has no `{shown}`");
            }
        }
    }
}
