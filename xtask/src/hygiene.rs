//! Repository rules that no compiler checks: the repository is public, files
//! stay small, and module names say what they hold.

use std::fs;
use std::path::Path;
use std::process::Command;

const RUST_MAX_LINES: usize = 400;
const DOC_MAX_LINES: usize = 800;
const VAGUE_NAMES: &[&str] = &["utils", "helpers", "common", "misc", "manager"];
const CODE_ROOTS: &[&str] = &["crates/", "xtask/"];

pub fn run(root: &Path) -> Result<(), String> {
    let mut problems = Vec::new();
    for file in repository_files(root)? {
        let Ok(bytes) = fs::read(root.join(&file)) else {
            continue; // Deleted in the working tree.
        };
        if bytes.contains(&0) {
            continue; // Binary file.
        }
        let text = String::from_utf8_lossy(&bytes);
        problems.extend(check_file(&file, &text));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

fn check_file(file: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if let Some(pattern) = home_path_in(line) {
            problems.push(format!(
                "{file}:{}: contains a home directory path (`{pattern}`); the repository is public",
                number + 1
            ));
        }
    }
    let lines = text.lines().count();
    let in_code = CODE_ROOTS.iter().any(|root| file.starts_with(root));
    let extension = Path::new(file)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase());
    if in_code && extension.as_deref() == Some("rs") && lines > RUST_MAX_LINES {
        problems.push(format!(
            "{file}: {lines} lines, more than {RUST_MAX_LINES}; split it by responsibility"
        ));
    }
    if extension.as_deref() == Some("md") && lines > DOC_MAX_LINES {
        problems.push(format!(
            "{file}: {lines} lines, more than {DOC_MAX_LINES}; split the document"
        ));
    }
    if in_code {
        for part in file.split('/') {
            let stem = part.split('.').next().unwrap_or(part);
            if VAGUE_NAMES.contains(&stem) {
                problems.push(format!(
                    "{file}: `{stem}` does not say what it holds; name the module by its purpose"
                ));
            }
        }
    }
    problems
}

/// Returns the home-directory prefix found in `line`, if any. The prefixes
/// are assembled at run time so that this file does not match itself.
fn home_path_in(line: &str) -> Option<String> {
    let prefixes = [
        format!("/{}/", "home"),
        format!("/{}/", "Users"),
        format!("{}\\{}\\", "C:", "Users"),
    ];
    for prefix in prefixes {
        let mut rest = line;
        while let Some(index) = rest.find(&prefix) {
            let after = &rest[index + prefix.len()..];
            if after.starts_with(|c: char| c.is_ascii_alphanumeric()) {
                return Some(prefix);
            }
            rest = after;
        }
    }
    None
}

fn repository_files(root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .current_dir(root)
        .output()
        .map_err(|e| format!("could not run git: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let mut files: Vec<String> = output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_home_directory_path() {
        let line = format!("see /{}/someone/project", "home");
        assert!(home_path_in(&line).is_some());
    }

    #[test]
    fn ignores_paths_that_only_resemble_a_home_directory() {
        assert!(home_path_in("the /home/ page and /usr/share").is_none());
    }

    #[test]
    fn rejects_vague_module_names_in_code_only() {
        assert_eq!(check_file("crates/engine/src/utils.rs", "").len(), 1);
        assert_eq!(
            check_file("spikes/layout/libs/utils/README.md", ""),
            Vec::<String>::new()
        );
    }

    #[test]
    fn rejects_oversized_rust_files_in_code() {
        let text = "x\n".repeat(RUST_MAX_LINES + 1);
        assert_eq!(check_file("crates/engine/src/plan.rs", &text).len(), 1);
    }
}
