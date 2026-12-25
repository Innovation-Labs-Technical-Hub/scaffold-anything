// What it checks exists on Windows only.
#![cfg(windows)]

use super::*;

/// Scenario: generation-safety: Refusal that names a path
#[test]
fn the_question_names_a_directory_typed_with_the_prefix_without_it() {
    let space = tempfile::tempdir().expect("a directory");
    let typed = format!(r"\\?\{}", space.path().display());
    std::fs::create_dir(space.path().join(".scaffold-staging")).expect("created");
    let journal = space.path().join(".scaffold-staging/journal.toml");
    std::fs::write(journal, "schema = 1\n").expect("written");
    let refused = check_directory(&typed).expect_err("unfinished");
    assert!(!refused.contains(r"\\?\"), "{refused}");
}
