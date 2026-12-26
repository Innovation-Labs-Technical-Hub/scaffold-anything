use std::fs;

use super::check;

/// Scenario: documentation-site: Links into the repository
#[test]
fn a_link_to_a_file_or_heading_that_is_not_there_is_named() {
    let root = tempfile::tempdir().expect("a directory");
    fs::write(
        root.path().join("GUIDE.md"),
        "# Guide\n\n## Set up & check\n",
    )
    .expect("a file");
    let link = |to: &str| {
        let text = format!(
            "[x](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/{to})\n"
        );
        check(root.path(), &[("a.md".to_owned(), text)])
    };
    assert_eq!(link("GUIDE.md"), Ok(()));
    assert_eq!(link("GUIDE.md#set-up--check"), Ok(()));
    for gone in ["GONE.md", "GUIDE.md#no-such", "guide.md"] {
        let said = link(gone).expect_err(gone).join("\n");
        assert!(said.contains("a.md") && said.contains(gone), "{said}");
    }
}
