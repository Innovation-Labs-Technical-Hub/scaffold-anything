//! What proves an option that is held back is what a project does by itself.

use std::fs;
use std::path::Path;

/// The commands of a workflow, each with the lines it has.
fn commands(workflow: &str) -> Vec<String> {
    let mut lines = workflow.lines().peekable();
    let mut found = Vec::new();
    while let Some(line) = lines.next() {
        let Some(command) = line
            .trim_start()
            .trim_start_matches("- ")
            .strip_prefix("run: ")
        else {
            continue;
        };
        if command != "|" {
            found.push(command.to_owned());
            continue;
        }
        let depth = line.len() - line.trim_start().len();
        let mut block = Vec::new();
        while let Some(next) = lines
            .next_if(|next| next.trim().is_empty() || next.len() - next.trim_start().len() > depth)
        {
            block.push(next.trim());
        }
        found.push(block.join("\n").trim().to_owned());
    }
    found
}

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Scenario: catalog: What releases an option
#[test]
fn an_option_held_back_is_proven_by_the_commands_of_its_project() {
    let proof = commands(&read(".github/workflows/platforms.yml"));
    for workflow in [
        "modules/stack/mobile/ts/expo/project/.github/workflows/mobile.yml",
        "modules/stack/desktop/go/wails/project/.github/workflows/desktop.yml",
    ] {
        let of_a_project = commands(&read(workflow));
        assert!(!of_a_project.is_empty(), "{workflow} has no command");
        for command in of_a_project {
            assert!(
                proof.contains(&command),
                "platforms.yml does not run this command of {workflow}:\n{command}"
            );
        }
    }
}

#[test]
fn a_changed_line_makes_another_command() {
    let one = "steps:\n  - run: |\n      a\n\n      b\n  - name: x\n    run: c\n";
    assert_eq!(commands(one), ["a\n\nb", "c"]);
}
