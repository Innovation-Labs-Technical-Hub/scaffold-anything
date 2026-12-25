//! What the documents say a first use needs, followed as written.

mod support;

use support::{done, read, scaffold, space, write};

/// The commands and answers files of a document: a fenced `toml` block is the
/// file the line before it names, and each `scaffold` line of a fenced `sh`
/// block is a command.
fn documented(text: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut files = Vec::new();
    let mut commands = Vec::new();
    let mut lines = text.lines();
    let mut before = "";
    while let Some(line) = lines.next() {
        let fence = line.trim_start().strip_prefix("```");
        if let Some(language) = fence {
            let block: Vec<&str> = lines
                .by_ref()
                .take_while(|line| line.trim() != "```")
                .collect();
            if language == "toml" {
                let named = before.split('`').nth(1).expect("the name of the file");
                files.push((named.to_owned(), block.join("\n") + "\n"));
            } else if language == "sh" {
                let scaffold = block.iter().filter(|line| line.starts_with("scaffold "));
                commands.extend(scaffold.map(|line| (*line).to_owned()));
            }
        } else if !line.trim().is_empty() {
            before = line;
        }
    }
    (files, commands)
}

/// Scenario: answers-file: Each offered combination from the README
#[test]
fn every_command_of_the_readme_creates_its_project() {
    let readme = include_str!("../../../README.md").replace("\r\n", "\n");
    let (_, section) = readme
        .split_once("\n### Create a tested combination\n")
        .expect("the section");
    let section = section.split("\n## ").next().unwrap_or(section);
    let (files, commands) = documented(section);
    assert!(commands.len() >= 6, "{commands:?}");
    let space = space();
    for (name, text) in &files {
        write(space.path(), name, text);
    }
    for command in &commands {
        let arguments: Vec<&str> = command.split_whitespace().skip(1).collect();
        done(space.path(), &arguments);
        let checked = done(space.path(), &["doctor", arguments[1]]);
        assert_eq!(checked.stdout, format!("{} is in order.\n", arguments[1]));
    }
    let used = commands.iter().filter(|c| c.contains("--answers")).count();
    assert_eq!(used, files.len(), "a file that no command reads");
}

/// Scenario: answers-file: Format in the help
#[test]
fn the_answers_file_of_the_help_is_accepted() {
    let space = space();
    let help = done(space.path(), &["new", "--help"]).stdout;
    let example: String = help
        .lines()
        .skip_while(|line| line.trim() != "schema = 1")
        .take_while(|line| !line.trim().is_empty())
        .flat_map(|line| [line.trim(), "\n"])
        .collect();
    assert!(example.starts_with("schema = 1\n"), "{help}");
    assert!(help.contains("TOML"), "{help}");
    assert!(help.contains("takes its default"), "{help}");
    write(space.path(), "answers.toml", &example);
    done(space.path(), &["new", "demo", "--answers", "answers.toml"]);
}

/// The README of a project with these platforms.
fn readme_of(platforms: &str) -> String {
    let space = space();
    let answers = format!("schema = 1\nplatforms = {platforms}\n");
    write(space.path(), "answers.toml", &answers);
    let ran = scaffold(space.path(), &["new", "demo", "--answers", "answers.toml"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    read(&space.path().join("demo"), "README.md").replace('\n', " ")
}

const BLOCKED: &str = "blocked a postinstall";

/// Scenario: generated-baseline: Project with a web app
#[test]
fn a_project_with_a_web_app_says_that_an_install_script_is_blocked() {
    let readme = readme_of(r#"["backend", "web"]"#);
    assert!(readme.contains(BLOCKED), "{readme}");
    assert!(readme.contains("`@astryxdesign/core`"), "{readme}");
    // Only the mobile app brings the other one.
    assert!(!readme.contains("`@parcel/watcher`"), "{readme}");
}

/// Scenario: generated-baseline: Project without a web app
#[test]
fn a_project_without_a_web_app_says_nothing_of_a_blocked_script() {
    for platforms in [r#"["backend"]"#, "[]"] {
        let readme = readme_of(platforms);
        assert!(!readme.contains("postinstall"), "{readme}");
    }
}

#[test]
fn the_readmes_say_which_changes_restart_a_service() {
    let space = space();
    let answers = "schema = 1\nplatforms = [\"backend\"]\n";
    write(space.path(), "answers.toml", answers);
    done(space.path(), &["new", "demo", "--answers", "answers.toml"]);
    let project = space.path().join("demo");
    for (path, restart) in [
        ("README.md", "stop `mise run dev` or `bun run dev`"),
        ("services/api/README.md", "stop `bun run dev`"),
    ] {
        let readme = read(&project, path).replace('\n', " ");
        for said in [
            "restarts when a file whose code it runs changes",
            "settings file, `.env` in ",
            "restarts nothing: ",
            restart,
            "and start it again",
        ] {
            assert!(readme.contains(said), "no `{said}` in {path}: {readme}");
        }
    }
}
