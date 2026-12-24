//! Agent files of this repository, through the same crate the tool uses for
//! generated projects.

use std::fmt::Write as _;
use std::path::Path;

use scaffold_agent_files::{SyncReport, shown};

pub fn check(root: &Path) -> Result<(), String> {
    let findings = scaffold_agent_files::check(root).map_err(|e| e.to_string())?;
    if findings.is_empty() {
        return Ok(());
    }
    let mut message = String::from("agent files are out of line with their source:");
    for finding in findings {
        let _ = write!(message, "\n  - {finding}");
    }
    message.push_str("\nRun `cargo xtask agents sync` for the generated files.");
    Err(message)
}

pub fn sync(root: &Path) -> Result<(), String> {
    let report = scaffold_agent_files::sync(root).map_err(|e| e.to_string())?;
    for line in changed(&report) {
        println!("{line}");
    }
    if report.findings.is_empty() {
        return Ok(());
    }
    let mut message = String::from("left for you to resolve:");
    for finding in report.findings {
        let _ = write!(message, "\n  - {finding}");
    }
    Err(message)
}

/// A line for each file the sync wrote or removed.
fn changed(report: &SyncReport) -> Vec<String> {
    let written = report.written.iter();
    let written = written.map(|path| format!("wrote   {}", shown(path)));
    let removed = report.removed.iter();
    let removed = removed.map(|path| format!("removed {}", shown(path)));
    written.chain(removed).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_synced_path_has_one_kind_of_separator() {
        let path = Path::new(".claude/skills").join("review").join("SKILL.md");
        let report = SyncReport {
            written: vec![path.clone()],
            removed: vec![path],
            findings: Vec::new(),
        };
        assert_eq!(
            changed(&report),
            [
                "wrote   .claude/skills/review/SKILL.md",
                "removed .claude/skills/review/SKILL.md"
            ]
        );
    }
}
