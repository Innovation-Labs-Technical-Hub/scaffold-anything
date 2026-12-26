//! The parts of the pages about a first use: what the release says, and what a
//! new project holds.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use scaffold_answers::{Answers, Project, Slug};
use scaffold_catalog::Messages;
use scaffold_compose::Engine;
use scaffold_questions::Choices;
use scaffold_tree::{Tree, TreePath};

use crate::release::{archive, first_use};

/// The example the pages create: `scaffold new shop --default`.
const DIRECTORY: &str = "shop";

/// The archives of the release of `version`, and the documented commands that
/// check one, unpack it and run it.
pub fn download(checks: &[(&str, &str)], runs: &[(&str, &str, &str)], version: &str) -> String {
    let mut part = format!(
        "{}\n\n## Download\n\nFrom the release, download `SHA256SUMS` and the archive of your \
         system into one directory.\n\n| Archive | System, as Rust names it |\n| --- | --- |\n",
        first_use::UNSIGNED
    );
    for target in archive::TARGETS {
        let file = archive::name(target, version).1;
        let _ = writeln!(part, "| `{file}` | `{target}` |");
    }
    part.push_str("\n## Check the download\n");
    let windows = archive::name("x86_64-pc-windows-msvc", version).1;
    for (system, command) in checks {
        block(&mut part, system, &command.replace("FILE", &windows));
    }
    part.push_str(
        "\nLinux and macOS say `OK` after the name of the archive; Windows says `True`.\n\n\
         ## Unpack and run\n\nThe archive unpacks into a directory of its own name. The command in \
         it is not on your `PATH`, so run it by its path. The commands below name an `x86_64` \
         archive; use the name of yours.\n",
    );
    for (system, unpack, run) in runs {
        let target = if system.contains("PowerShell") {
            "x86_64-pc-windows-msvc"
        } else {
            "x86_64-unknown-linux-musl"
        };
        let name = archive::name(target, version).0;
        let commands = format!("{unpack}\n{run}").replace("NAME", &name);
        block(&mut part, system, &commands);
    }
    part
}

fn block(part: &mut String, system: &str, commands: &str) {
    let shell = if system.contains("PowerShell") {
        "powershell"
    } else {
        "sh"
    };
    let _ = write!(part, "\n{system}:\n\n```{shell}\n{commands}\n```\n");
}

/// The project `scaffold new shop --default` writes.
fn example(engine: &Engine) -> Result<Tree, String> {
    let answered = engine.questions().resolve(&Choices::new());
    let answered = answered.map_err(|error| error.to_string())?;
    let answers = Answers {
        project: Project {
            name: DIRECTORY.to_owned(),
            slug: Slug::new(DIRECTORY).map_err(|error| error.to_string())?,
            copyright_holder: format!("The {DIRECTORY} authors"),
            year: 2026,
        },
        choices: answered.into_iter().map(|a| (a.key, a.choice)).collect(),
    };
    engine.generate(&answers).map_err(|error| error.to_string())
}

/// The table under `## Settings` of a README of the example project. The text
/// around it speaks of files from where the README lies.
pub fn settings(engine: &Engine, readme: &str) -> Result<String, String> {
    let tree = example(engine)?;
    let path = TreePath::new(readme).map_err(|error| error.to_string())?;
    let file = tree
        .get(&path)
        .ok_or_else(|| format!("a new project has no {readme}"))?;
    let text = String::from_utf8_lossy(&file.bytes);
    let table: Vec<&str> = text
        .split_once("\n## Settings\n")
        .map_or_default(|(_, after)| after.split("\n## ").next().unwrap_or_default())
        .lines()
        .filter(|line| line.starts_with('|'))
        .collect();
    if table.is_empty() {
        return Err(format!(
            "{readme} has no table of settings under `## Settings`"
        ));
    }
    Ok(format!("{}\n", table.join("\n")))
}

/// What the command prints after it created the example. `messages` are the
/// texts of the command.
pub fn created(messages: &str) -> Result<String, String> {
    let messages = Messages::parse(messages)?;
    // The command names the whole path, which is another one on every computer.
    let path = format!("<full path of {DIRECTORY}>");
    let values = [("name", DIRECTORY), ("path", path.as_str())];
    let lines: Vec<String> = ["done.created", "done.next"]
        .iter()
        .map(|id| messages.fill(id, &values))
        .collect();
    Ok(format!("```text\n{}\n```\n", lines.join("\n")))
}

/// The tools the example project needs.
pub fn tools(engine: &Engine) -> Result<String, String> {
    Ok(format!("{}.\n", first_use::tools(&example(engine)?)?))
}

/// What lies at the top of the example project.
pub fn top_level(engine: &Engine) -> Result<String, String> {
    let tree = example(engine)?;
    let entries: BTreeSet<String> = tree
        .iter()
        .map(|(path, _)| match path.as_str().split_once('/') {
            Some((directory, _)) => format!("{directory}/"),
            None => path.as_str().to_owned(),
        })
        .collect();
    let entries: Vec<String> = entries.into_iter().collect();
    Ok(format!("```text\n{}\n```\n", entries.join("\n")))
}
