//! Agent files of this repository, through the same crate the tool uses for
//! generated projects.

use std::fmt::Write as _;
use std::path::Path;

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
    for path in &report.written {
        println!("wrote   {}", path.display());
    }
    for path in &report.removed {
        println!("removed {}", path.display());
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
