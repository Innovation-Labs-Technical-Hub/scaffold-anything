//! Checking and syncing agent files on real directories.

use std::fs;
use std::path::{Path, PathBuf};

use scaffold_agent_files::{Error, Finding, check, sync};

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temporary directory");
    put(dir.path(), "AGENTS.md", "# Agent instructions\n");
    put(dir.path(), "CLAUDE.md", "@AGENTS.md\n");
    dir
}

fn put(root: &Path, relative: &str, content: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("has a parent")).expect("create directories");
    fs::write(path, content).expect("write file");
}

/// What the check says, as it is printed.
fn reports(root: &Path) -> Vec<String> {
    let findings = check(root).expect("check runs");
    findings.iter().map(Finding::to_string).collect()
}

fn skill(root: &Path, name: &str, description: &str) {
    put(
        root,
        &format!(".agents/skills/{name}/SKILL.md"),
        &format!("---\nname: {name}\ndescription: {description}\n---\n\nSteps.\n"),
    );
}

#[test]
fn an_empty_project_with_both_instruction_files_is_in_sync() {
    let dir = project();
    assert_eq!(check(dir.path()).expect("check runs"), Vec::new());
}

#[test]
fn sync_copies_every_skill_file_for_claude_and_check_then_passes() {
    let dir = project();
    skill(dir.path(), "write-spec", "Writes a spec before code");
    put(
        dir.path(),
        ".agents/skills/write-spec/references/format.md",
        "Format.\n",
    );

    let report = sync(dir.path()).expect("sync runs");

    assert_eq!(
        report.written,
        vec![
            PathBuf::from(".claude/skills/write-spec/SKILL.md"),
            PathBuf::from(".claude/skills/write-spec/references/format.md"),
        ]
    );
    assert_eq!(
        fs::read_to_string(
            dir.path()
                .join(".claude/skills/write-spec/references/format.md")
        )
        .expect("generated file"),
        "Format.\n"
    );
    assert_eq!(check(dir.path()).expect("check runs"), Vec::new());
}

#[test]
fn check_reports_a_hand_edited_copy_and_sync_restores_it() {
    let dir = project();
    skill(dir.path(), "review", "Reviews a change");
    sync(dir.path()).expect("first sync");
    put(
        dir.path(),
        ".claude/skills/review/SKILL.md",
        "edited by hand\n",
    );

    assert_eq!(
        check(dir.path()).expect("check runs"),
        vec![Finding::GeneratedDiffers {
            path: PathBuf::from(".claude/skills/review/SKILL.md")
        }]
    );
    sync(dir.path()).expect("second sync");
    assert_eq!(check(dir.path()).expect("check runs"), Vec::new());
}

#[test]
fn a_file_removed_from_the_source_is_removed_from_the_copy() {
    let dir = project();
    skill(dir.path(), "review", "Reviews a change");
    put(dir.path(), ".agents/skills/review/old/notes.md", "old\n");
    sync(dir.path()).expect("first sync");
    fs::remove_dir_all(dir.path().join(".agents/skills/review/old")).expect("remove source");

    let report = sync(dir.path()).expect("second sync");

    assert_eq!(
        report.removed,
        vec![PathBuf::from(".claude/skills/review/old/notes.md")]
    );
    assert!(!dir.path().join(".claude/skills/review/old").exists());
    assert_eq!(check(dir.path()).expect("check runs"), Vec::new());
}

#[test]
fn a_skill_that_exists_only_for_claude_is_reported_and_kept() {
    let dir = project();
    put(
        dir.path(),
        ".claude/skills/mine/SKILL.md",
        "a person's own skill\n",
    );

    let report = sync(dir.path()).expect("sync runs");

    let expected = Finding::SkillWithoutSource {
        dir: PathBuf::from(".claude/skills/mine"),
    };
    assert_eq!(report.findings, vec![expected.clone()]);
    assert!(dir.path().join(".claude/skills/mine/SKILL.md").exists());
    assert_eq!(check(dir.path()).expect("check runs"), vec![expected]);
}

#[test]
fn an_invalid_skill_stops_the_sync_before_anything_is_written() {
    let dir = project();
    skill(dir.path(), "good", "A valid skill");
    put(
        dir.path(),
        ".agents/skills/bad/SKILL.md",
        "---\nname: other-name\ndescription: x\n---\n",
    );

    let error = sync(dir.path()).expect_err("sync refuses");

    assert!(matches!(error, Error::InvalidSource { ref findings } if findings.len() == 1));
    assert!(error.to_string().contains("must equal the directory name"));
    assert!(!dir.path().join(".claude").exists());
}

#[test]
fn a_skill_without_description_is_invalid() {
    let dir = project();
    put(
        dir.path(),
        ".agents/skills/terse/SKILL.md",
        "---\nname: terse\n---\n",
    );

    let findings = check(dir.path()).expect("check runs");

    assert!(matches!(
        findings.as_slice(),
        [Finding::InvalidSkill { reason, .. }] if reason.contains("description")
    ));
}

#[test]
fn claude_md_must_only_import_agents_md_and_is_never_overwritten() {
    let dir = project();
    put(dir.path(), "CLAUDE.md", "# Separate rules\n");

    assert_eq!(
        check(dir.path()).expect("check runs"),
        vec![Finding::ClaudeMdNotAnImport]
    );
    let report = sync(dir.path()).expect("sync runs");
    assert_eq!(report.findings, vec![Finding::ClaudeMdNotAnImport]);
    assert_eq!(
        fs::read_to_string(dir.path().join("CLAUDE.md")).expect("still there"),
        "# Separate rules\n"
    );
}

#[test]
fn a_missing_claude_md_is_created_by_the_sync() {
    let dir = project();
    fs::remove_file(dir.path().join("CLAUDE.md")).expect("remove");

    assert_eq!(
        check(dir.path()).expect("check runs"),
        vec![Finding::ClaudeMdMissing]
    );
    let report = sync(dir.path()).expect("sync runs");
    assert_eq!(report.written, vec![PathBuf::from("CLAUDE.md")]);
    assert_eq!(
        fs::read_to_string(dir.path().join("CLAUDE.md")).expect("created"),
        "@AGENTS.md\n"
    );
}

#[test]
fn agents_md_must_exist_and_stay_within_what_agents_read() {
    let dir = project();
    fs::remove_file(dir.path().join("AGENTS.md")).expect("remove");
    assert_eq!(
        check(dir.path()).expect("check runs"),
        vec![Finding::AgentsMdMissing]
    );

    put(dir.path(), "AGENTS.md", &"x".repeat(40 * 1024));
    assert_eq!(
        check(dir.path()).expect("check runs"),
        vec![Finding::AgentsMdTooLarge { bytes: 40 * 1024 }]
    );
}

#[cfg(unix)] // Windows: needs symbolic links, which a user may not create there by default.
#[test]
fn a_link_where_the_sync_writes_is_reported_and_not_followed() {
    use std::os::unix::fs::symlink;
    let outside = tempfile::tempdir().expect("temporary directory");
    put(outside.path(), "skills/review/SKILL.md", "a person's own\n");
    put(outside.path(), "review/SKILL.md", "a person's own\n");
    for (link, leads_to) in [
        ("CLAUDE.md", "nowhere"),
        (".claude", "."),
        (".claude/skills", "skills"),
        (".claude/skills/review", "review"),
        (".claude/skills/review/SKILL.md", "review/SKILL.md"),
    ] {
        let dir = project();
        skill(dir.path(), "review", "Reviews a change");
        let place = dir.path().join(link);
        fs::create_dir_all(place.parent().expect("has a parent")).expect("create directories");
        if link == "CLAUDE.md" {
            fs::remove_file(&place).expect("removed");
        }
        symlink(outside.path().join(leads_to), &place).expect("linked");

        let expected = Finding::Link {
            path: PathBuf::from(link),
        };
        assert_eq!(check(dir.path()).expect("check runs"), vec![expected]);
        assert!(matches!(sync(dir.path()), Err(Error::InvalidSource { .. })));
        assert!(place.is_symlink());
        assert!(!outside.path().join("nowhere").exists());
        for own in ["skills/review/SKILL.md", "review/SKILL.md"] {
            let text = fs::read_to_string(outside.path().join(own)).expect("kept");
            assert_eq!(text, "a person's own\n");
        }
    }
}

/// Scenario: project-check: Paths written one way
#[test]
fn a_problem_in_a_skill_file_names_it_from_the_project_directory() {
    let long = "x".repeat(1025);
    let long = format!("---\nname: review\ndescription: {long}\n---\n");
    for (text, said) in [
        ("# Title\n", "must start with a `---` front matter line"),
        (
            "---\nname: review\n",
            "its front matter has no closing `---` line",
        ),
        ("---\ndescription: D\n---\n", "has no `name`"),
        ("---\nname: review\n---\n", "has no `description`"),
        (&long, "the description is longer than 1024 characters"),
        (
            "---\nname: other\ndescription: D\n---\n",
            "the name `other` must equal the directory name `review`",
        ),
    ] {
        let dir = project();
        put(dir.path(), ".agents/skills/review/SKILL.md", text);
        let expected = format!(".agents/skills/review/SKILL.md: {said}");
        assert_eq!(reports(dir.path()), [expected]);
    }
}

/// Scenario: project-check: Paths written one way
#[test]
fn a_problem_of_a_skill_as_a_whole_names_its_directory() {
    let dir = project();
    skill(dir.path(), "Bad_Name", "A name nobody may use");
    put(dir.path(), ".agents/skills/empty/note.md", "note\n");
    put(dir.path(), ".agents/skills/loose.md", "text\n");
    let form = "the name `Bad_Name` must be 1 to 64 lowercase letters, digits and single hyphens";
    assert_eq!(
        reports(dir.path()),
        [
            format!(".agents/skills/Bad_Name: {form}"),
            ".agents/skills/empty: has no SKILL.md".to_owned(),
            ".agents/skills/loose.md: is not a directory; a skill is a directory".to_owned(),
        ]
    );
}

/// Scenario: project-check: Paths written one way
#[cfg(unix)] // Windows: needs symbolic links, which a user may not create there by default.
#[test]
fn a_link_inside_a_skill_is_named_from_the_project_directory() {
    for link in ["linked", "references/linked", "references/deeper/linked"] {
        let dir = project();
        skill(dir.path(), "review", "Reviews a change");
        let place = dir.path().join(".agents/skills/review").join(link);
        fs::create_dir_all(place.parent().expect("has a parent")).expect("create directories");
        std::os::unix::fs::symlink("nowhere", &place).expect("linked");

        let said = "is a symbolic link; skills hold plain files only";
        let expected = format!(".agents/skills/review/{link}: {said}");
        assert_eq!(reports(dir.path()), [expected]);
    }
}

/// Scenario: project-check: Paths written one way
#[test]
fn a_path_in_a_report_has_one_kind_of_separator() {
    let nested = |names: [&str; 3]| names.iter().collect::<PathBuf>();
    let copy = nested([".claude/skills", "review", "SKILL.md"]);
    let skill = Path::new(".agents/skills").join("review");
    let reports = [
        Finding::GeneratedDiffers { path: copy.clone() }.to_string(),
        Finding::GeneratedMissing { path: copy.clone() }.to_string(),
        Finding::GeneratedStale { path: copy.clone() }.to_string(),
        Finding::Link { path: copy.clone() }.to_string(),
        Finding::InTheWay { path: copy.clone() }.to_string(),
        Finding::SkillWithoutSource { dir: skill.clone() }.to_string(),
        Finding::InvalidSkill {
            dir: skill,
            file: Some(Path::new("references").join("linked")),
            reason: "has no SKILL.md".to_owned(),
        }
        .to_string(),
        Error::Io {
            path: copy,
            source: std::io::Error::other("refused"),
        }
        .to_string(),
    ];
    for report in reports {
        assert!(!report.contains('\\'), "{report}");
    }
}

/// Scenario: project-check: Paths written one way
#[test]
fn a_skill_the_check_refuses_is_named_with_one_kind_of_separator() {
    let dir = project();
    put(dir.path(), ".agents/skills/review/note.md", "note\n");
    let findings = check(dir.path()).expect("check runs");
    assert_ne!(findings, Vec::new());
    for finding in findings {
        let finding = finding.to_string();
        assert!(!finding.contains('\\'), "{finding}");
    }
}

/// Scenario: project-check: Paths written one way
#[test]
fn a_full_path_in_a_report_has_one_kind_of_separator() {
    let dir = project();
    let report = Error::Io {
        path: dir.path().join(".claude/skills/review/SKILL.md"),
        source: std::io::Error::other("refused"),
    }
    .to_string();
    let has_both = report.contains('/') && report.contains('\\');
    assert!(!has_both, "{report}");
}

/// Scenario: project-check: Directory given in full
#[cfg(windows)]
#[test]
fn a_path_from_a_drive_a_share_or_a_separator_has_backslashes() {
    use scaffold_agent_files::shown;

    for (path, written) in [
        (r"\a/b", r"\a\b"),
        ("C:a/b", r"C:a\b"),
        ("C:/a/b", r"C:\a\b"),
        ("//server/share/a", r"\\server\share\a"),
        (r"\\server/share\a", r"\\server\share\a"),
        ("//?/C:/a", r"\\?\C:\a"),
        (r"\\?\C:\a/b", r"\\?\C:\a\b"),
    ] {
        assert_eq!(shown(Path::new(path)), written, "{path}");
    }
}
