//! What a fresh project is worth on its own: its checks, documents and
//! containers, without the `scaffold` command.

mod support;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use support::{Ran, done, edit, project, project_without_a_platform, read, space, write};

const SKILL: &str = ".agents/skills/agent-files/SKILL.md";
const COPY: &str = ".claude/skills/agent-files/SKILL.md";

/// Runs a script of the project with Node.js and nothing else: no other
/// program, `scaffold` included, is on its search path.
fn node(root: &Path, arguments: &[&str]) -> Ran {
    let searched = env::var_os("PATH").unwrap_or_default();
    let node = env::split_paths(&searched)
        .map(|directory| directory.join("node"))
        .find(|node| node.is_file())
        .expect("the tests need Node.js");
    Command::new(node)
        .args(arguments)
        .current_dir(root)
        .env_clear()
        .envs([("OPENSPEC_TELEMETRY", "0"), ("DO_NOT_TRACK", "1")])
        .envs([("HOME", root)])
        .output()
        .expect("Node.js runs")
        .into()
}

fn agent_check(root: &Path) -> Ran {
    node(root, &["tools/agent-files.mjs", "check"])
}

/// Scenario: generated-baseline: Baseline only
#[test]
fn without_a_platform_every_directory_says_what_belongs_in_it() {
    let space = project_without_a_platform();
    let root = space.path().join("demo");
    assert!(!root.join("apps").exists());
    assert!(!root.join("services").exists());
    for directory in [
        "libs/core",
        "libs/utils",
        "contracts",
        "infra/docker",
        "infra/terraform",
        ".principles",
        ".design",
        "openspec",
        "tools",
    ] {
        let text = read(&root, &format!("{directory}/README.md"));
        assert!(text.lines().count() > 3, "{directory}: {text}");
    }
}

/// Scenario: generated-baseline: Record of the answers
#[test]
fn a_decision_record_lists_every_answer() {
    let space = space();
    write(
        space.path(),
        "scaffold.toml",
        "schema = 1\n[project]\nname = \"Order Desk\"\nlicense = \"apache-2.0\"\n\
         copyright_holder = \"Acme\"\nyear = 2024\n",
    );
    done(space.path(), &["new", "--answers", "scaffold.toml"]);
    let record = read(
        &space.path().join("order-desk"),
        ".design/decisions/0001-starting-choices.md",
    );
    for answer in ["Order Desk", "`order-desk`", "2024 Acme", "Apache"] {
        assert!(record.contains(answer), "no `{answer}` in {record}");
    }
}

/// Scenario: generated-baseline: Nothing to run yet
#[test]
fn a_project_without_a_service_does_not_ask_to_start_one() {
    let space = project_without_a_platform();
    let root = space.path().join("demo");
    let compose = read(&root, "compose.yaml");
    let settings: Vec<&str> = compose
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    // Docker Compose accepts a project without a service in this form.
    assert_eq!(settings, ["name: demo", "include: []"]);
    let readme = read(&root, "README.md");
    assert!(!readme.contains("docker compose"), "{readme}");
    assert!(readme.contains("nothing to run"), "{readme}");
}

/// Scenario: answers-file: Hash recorded
#[test]
fn every_written_file_is_listed_with_its_hash() {
    let space = project();
    let root = space.path().join("demo");
    let list = read(&root, ".scaffold/files.toml");
    let written = support::picture(&root);
    let files = written
        .iter()
        .filter(|(_, (kind, _))| kind.contains("is_file: true"));
    let mut listed = 0;
    for (path, _) in files.filter(|(path, _)| *path != ".scaffold/files.toml") {
        assert!(list.contains(path.as_str()), "{path} is not listed");
        listed += 1;
    }
    assert!(listed > 40, "only {listed} files were looked at");
    assert_eq!(list.matches("\nsha256 = ").count(), listed);
    // The hash of the one line of CLAUDE.md, from `sha256sum`.
    let hash = "336cc4fbf19beaada7ccf9986414fa91851a8d7a07dfb3ccbe800a69eed0ab49";
    assert!(list.contains(hash), "{list}");
}

/// Scenario: generated-baseline: Tool absent
///
/// `cargo xtask combinations` also installs the tools of every tested
/// combination and runs all its checks without the command.
#[test]
fn the_checks_run_with_node_alone() {
    let space = project();
    let ran = agent_check(&space.path().join("demo"));
    assert_eq!(ran.code, Some(0), "{ran:?}");
}

/// Scenario: generated-baseline: Validation passes
#[test]
fn strict_validation_of_the_specs_passes() {
    let space = project();
    let root = space.path().join("demo");
    // The version the project pins is the one this repository uses.
    let package = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../node_modules/@fission-ai/openspec")
        .canonicalize()
        .expect("OpenSpec is installed: run `npm ci`");
    let version = read(&package, "package.json");
    let version = version.split("\"version\": \"").nth(1).expect("a version");
    let version = version.split('"').next().expect("a version");
    assert!(
        read(&root, "tools/package.json")
            .contains(&format!("\"@fission-ai/openspec\": \"{version}\""))
    );
    let program: PathBuf = package.join("bin/openspec.js");
    let ran = node(
        &root,
        &[
            program.to_str().expect("UTF-8"),
            "validate",
            "--all",
            "--strict",
            "--no-interactive",
        ],
    );
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let said = format!("{}{}", ran.stdout, ran.stderr);
    assert!(said.contains("Totals: 1 passed, 0 failed"), "{said}");
}

/// Scenario: generated-baseline: Drift detected
#[test]
fn an_edited_skill_fails_the_check_until_the_sync() {
    let space = project();
    let root = space.path().join("demo");
    edit(&root, SKILL, "\n# ", "\n# My ");
    let ran = agent_check(&root);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(ran.stderr.contains(COPY), "{}", ran.stderr);
    assert!(ran.stderr.contains("npm --prefix tools run sync:agents"));
    let ran = node(&root, &["tools/agent-files.mjs", "sync"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(read(&root, SKILL), read(&root, COPY));
    assert_eq!(agent_check(&root).code, Some(0));
}

/// One rule of the agent check: how to break it, and the file it must name.
type Broken = (&'static str, fn(&Path), &'static str);

const RULES: &[Broken] = &[
    (
        "instructions exist",
        |r| remove(r, "AGENTS.md"),
        "AGENTS.md",
    ),
    (
        "instructions are short enough to be read",
        |r| write(r, "AGENTS.md", &"word ".repeat(7000)),
        "AGENTS.md",
    ),
    ("the import exists", |r| remove(r, "CLAUDE.md"), "CLAUDE.md"),
    (
        "the import holds nothing else",
        |r| write(r, "CLAUDE.md", "@AGENTS.md\nMore.\n"),
        "CLAUDE.md",
    ),
    (
        "a skill is a directory",
        |r| write(r, ".agents/skills/loose.md", "text"),
        ".agents/skills/loose.md",
    ),
    (
        "a skill has its file",
        |r| remove(r, SKILL),
        ".agents/skills/agent-files",
    ),
    (
        "a skill has front matter",
        |r| both(r, "agent-files", "No front matter.\n"),
        ".agents/skills/agent-files",
    ),
    (
        "a skill is named like its directory",
        |r| both(r, "agent-files", "---\nname: other\ndescription: D\n---\n"),
        ".agents/skills/agent-files",
    ),
    (
        "a name has a fixed form",
        |r| both(r, "Bad_Name", "---\nname: Bad_Name\ndescription: D\n---\n"),
        ".agents/skills/Bad_Name",
    ),
    (
        "a skill says when to use it",
        |r| both(r, "agent-files", "---\nname: agent-files\n---\n"),
        ".agents/skills/agent-files",
    ),
    (
        "a description is short",
        |r| {
            let long = "x".repeat(1025);
            let text = format!("---\nname: agent-files\ndescription: {long}\n---\n");
            both(r, "agent-files", &text);
        },
        ".agents/skills/agent-files",
    ),
    ("a skill holds no link", link, ".agents/skills/agent-files"),
    (
        "a copy is no link",
        |r| {
            remove(r, COPY);
            link_to(r, "README.md", COPY);
        },
        COPY,
    ),
    ("every skill has a copy", |r| remove(r, COPY), COPY),
    ("a copy equals its source", |r| write(r, COPY, "mine"), COPY),
    (
        "a copy has a source",
        |r| write(r, ".claude/skills/agent-files/old.md", "old"),
        ".claude/skills/agent-files/old.md",
    ),
    (
        "a directory stands where a copy has a file",
        |r| {
            remove(r, COPY);
            fs::create_dir(r.join(COPY)).expect("created");
        },
        COPY,
    ),
    (
        "a directory stands where CLAUDE.md belongs",
        |r| {
            remove(r, "CLAUDE.md");
            fs::create_dir(r.join("CLAUDE.md")).expect("created");
        },
        "CLAUDE.md",
    ),
    (
        "a directory stands where AGENTS.md belongs",
        |r| {
            remove(r, "AGENTS.md");
            fs::create_dir(r.join("AGENTS.md")).expect("created");
        },
        "AGENTS.md",
    ),
    (
        "a file stands where the copies have their directory",
        |r| {
            fs::remove_dir_all(r.join(".claude")).expect("removed");
            write(r, ".claude", "mine");
        },
        ".claude",
    ),
    (
        "a skill is written in the source",
        |r| {
            fs::create_dir(r.join(".claude/skills/mine")).expect("created");
            write(r, ".claude/skills/mine/SKILL.md", "mine");
        },
        ".claude/skills/mine",
    ),
];

fn remove(root: &Path, path: &str) {
    fs::remove_file(root.join(path)).expect("removed");
}

/// Writes a skill and an equal copy, so that only the skill itself is wrong.
fn both(root: &Path, skill: &str, text: &str) {
    for skills in [".agents/skills", ".claude/skills"] {
        fs::create_dir_all(root.join(skills).join(skill)).expect("created");
        write(root, &format!("{skills}/{skill}/SKILL.md"), text);
    }
}

fn link(root: &Path) {
    link_to(root, "README.md", ".agents/skills/agent-files/linked.md");
}

fn link_to(root: &Path, from: &str, to: &str) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.join(from), root.join(to)).expect("linked");
}

#[test]
fn a_file_where_a_copy_has_a_directory_is_named_and_kept() {
    let space = project();
    let root = space.path().join("demo");
    fs::remove_dir_all(root.join(".claude/skills/agent-files")).expect("removed");
    write(&root, ".claude/skills/agent-files", "mine\n");
    for command in ["sync", "check"] {
        let ran = node(&root, &["tools/agent-files.mjs", command]);
        assert_eq!(ran.code, Some(1), "{ran:?}");
        let named = ".claude/skills/agent-files: is a file where a directory belongs";
        assert!(ran.stderr.contains(named), "{ran:?}");
    }
    assert_eq!(read(&root, ".claude/skills/agent-files"), "mine\n");
}

/// Scenario: generated-baseline: Link among the copies
#[test]
#[cfg(unix)]
fn the_sync_does_not_write_or_remove_through_a_link() {
    let copies = [
        "CLAUDE.md",
        ".claude",
        ".claude/skills",
        ".claude/skills/agent-files",
        COPY,
    ];
    for copy in copies {
        let space = project();
        let root = space.path().join("demo");
        // What was there is now somewhere else, with a file more.
        let outside = space.path().join("outside");
        fs::rename(root.join(copy), &outside).expect("moved");
        if outside.is_dir() {
            write(&outside, "mine.md", "mine\n");
        } else {
            write(space.path(), "outside", "mine\n");
        }
        std::os::unix::fs::symlink(&outside, root.join(copy)).expect("linked");
        let before = support::picture(space.path());
        for command in ["sync", "check"] {
            let ran = node(&root, &["tools/agent-files.mjs", command]);
            assert_eq!(ran.code, Some(1), "{copy}: {ran:?}");
            assert!(
                ran.stderr.contains(&format!("{copy}: is a link")),
                "{ran:?}"
            );
            support::assert_same(&support::picture(space.path()), &before);
        }
    }
}

/// Scenario: generated-baseline: Every rule can fail
///
/// `scaffold doctor` checks the same rules with code of its own, so both are
/// held against the same broken projects.
#[test]
#[cfg(unix)]
fn each_rule_of_the_agent_check_fails_when_it_is_broken() {
    let space = project();
    let root = space.path().join("demo");
    for (rule, break_it, named) in RULES {
        break_it(&root);
        let own = agent_check(&root);
        assert_eq!(own.code, Some(1), "{rule}: {own:?}");
        assert!(own.stderr.contains(named), "{rule}: {}", own.stderr);
        let doctor = support::scaffold(space.path(), &["doctor", "demo"]);
        assert_eq!(doctor.code, Some(1), "{rule}: {doctor:?}");
        assert!(doctor.stdout.contains(named), "{rule}: {}", doctor.stdout);
        fs::remove_dir_all(&root).expect("removed");
        done(space.path(), &["new", "demo", "--default"]);
    }
}
