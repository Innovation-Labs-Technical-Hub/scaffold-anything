//! What the page of a release says, and how the release is created.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use scaffold_compose::Engine;

use crate::release::archive::{self, TARGETS};
use crate::release::collect::SUMS;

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
        "An early version for testers. Anything in it can change before the first release.

The builds are not signed or notarised, so macOS may block the program and Windows may warn about it.

## Download and check

Download the archive of your system and `{SUMS}` into one directory, then check the archive.
"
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
## If macOS blocks the program

This has not been tried on a Mac. Apple says how to allow a program that macOS blocked: in System
Settings, under Privacy & Security, with Open Anyway (<https://support.apple.com/102445>).
Only do that for a download whose check said `OK`.

The `.cdx.json` file beside an archive is its bill of materials in CycloneDX: the Rust libraries
in the command, without the standard library and musl.

Every file also has a build provenance attestation, which the GitHub CLI checks with
`gh attestation verify <file> --repo {repository}`.

## Tested combinations

The binary holds these combinations. Each is created and checked before a release.

| Combination | Answers | Offered |
| --- | --- | --- |
"
    );
    page.push_str(&combinations(version)?);
    Ok(page)
}

/// A row for every combination of the catalog that is built into the command.
fn combinations(version: &str) -> Result<String, String> {
    let engine = Engine::load(&scaffold_sources::embedded(), version).map_err(|problems| {
        let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
        problems.join("\n")
    })?;
    let engine = engine.with_held_back();
    let mut rows = String::new();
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
        let _ = writeln!(rows, "| `{id}` | {} | {offered} |", answers.join("; "));
    }
    Ok(rows)
}

/// The file that tells the publishing job what to ask `gh release create`, one
/// argument a line.
pub const PUBLICATION: &str = "publication.txt";

/// What `gh` is asked to do: a prerelease for a tag that exists.
pub fn publication(tag: &str, directory: &str, version: &str) -> Vec<String> {
    let file = |name: &str| format!("{directory}/{name}");
    let title = format!("scaffold {tag}");
    let notes = file(NOTES);
    let mut arguments: Vec<String> = [
        tag,
        "--prerelease",
        "--verify-tag",
        "--title",
        &title,
        "--notes-file",
        &notes,
    ]
    .map(str::to_owned)
    .to_vec();
    arguments.extend(TARGETS.map(|target| file(&archive::name(target, version).1)));
    arguments.extend(TARGETS.map(|target| file(&archive::bill(target, version))));
    arguments.push(file(SUMS));
    arguments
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
        // Held back, with the reason of the catalog.
        assert!(row("mobile").contains("Nobody has used its app"), "{page}");
        for (_, command) in CHECKS {
            let command = command.replace("FILE", "scaffold-1.0.0-x86_64-pc-windows-msvc.zip");
            assert!(page.contains(&command), "no `{command}` in {page}");
        }
    }

    /// Scenario: release: Prerelease with provenance
    #[test]
    fn the_release_is_a_prerelease_of_an_existing_tag_with_every_file() {
        let asked = publication("v1.0.0", "dist", "1.0.0");
        assert_eq!(asked[0], "v1.0.0");
        for part in [
            "--prerelease",
            "--verify-tag",
            "dist/notes.md",
            "dist/SHA256SUMS",
        ] {
            assert!(asked.iter().any(|a| a == part), "no `{part}` in {asked:?}");
        }
        for target in TARGETS {
            let archive = format!("dist/{}", archive::name(target, "1.0.0").1);
            assert!(asked.contains(&archive), "no `{archive}` in {asked:?}");
            let bill = format!("dist/{}", archive::bill(target, "1.0.0"));
            assert!(asked.contains(&bill), "no `{bill}` in {asked:?}");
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
