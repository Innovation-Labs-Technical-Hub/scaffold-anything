//! The part of the page of the commands that the command says itself.

use std::fmt::Write as _;

/// The help of each command, then the exit codes.
pub fn page(help: &[(String, String)], exit_codes: &[(u8, String)]) -> String {
    let mut page = String::new();
    for (command, help) in help {
        let help = help.trim_end();
        let _ = write!(page, "## {command}\n\n```text\n{help}\n```\n\n");
    }
    page.push_str("## Exit codes\n\n| Code | Means |\n| --- | --- |\n");
    for (code, means) in exit_codes {
        let _ = writeln!(page, "| `{code}` | {means} |");
    }
    page
}
