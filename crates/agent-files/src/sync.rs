//! Comparing and writing the generated copies of the agent files.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::instructions::{self, ClaudeMd};
use crate::skills::sorted_entries;
use crate::{
    CLAUDE_MD, CLAUDE_MD_CONTENT, CLAUDE_SKILLS_DIR, Error, Finding, SKILLS_SOURCE_DIR, Skill,
    discover_skills,
};

/// What a sync changed and what it left for a person to resolve.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SyncReport {
    /// Files written, relative to the root.
    pub written: Vec<PathBuf>,
    /// Generated files removed because their source is gone, relative to the root.
    pub removed: Vec<PathBuf>,
    /// Problems the sync does not fix on its own, because fixing them could
    /// destroy a person's work.
    pub findings: Vec<Finding>,
}

/// Reports every difference between the agent files and their source.
/// Changes nothing. An empty result means the files are in sync.
///
/// # Errors
///
/// Returns an error when a file cannot be read.
pub fn check(root: &Path) -> Result<Vec<Finding>, Error> {
    let mut findings = Vec::new();
    findings.extend(instructions::check_agents_md(root)?);
    let (skills, invalid) = discover_skills(root)?;
    let obstacles = obstacles(root, &skills)?;
    if !obstacles.is_empty() {
        // What is behind a link says nothing about the copy.
        findings.extend(invalid);
        findings.extend(obstacles);
        return Ok(findings);
    }
    findings.extend(instructions::claude_md_finding(
        &instructions::read_claude_md(root)?,
    ));
    let invalid_names = invalid_skill_names(&invalid);
    findings.extend(invalid);
    for change in compare(root, &skills, &invalid_names)? {
        findings.push(change.finding);
    }
    Ok(findings)
}

/// Brings the generated agent files in line with their source.
///
/// Writes generated skill files that are missing or differ, removes generated
/// files whose source is gone, and creates `CLAUDE.md` when it is missing. It
/// never overwrites a `CLAUDE.md` with other content and never removes a skill
/// directory that has no source; those are reported instead.
///
/// # Errors
///
/// Refuses to write anything when a skill source is invalid or something else
/// stands where it writes, a symbolic link for example, and fails when a file cannot be read or written.
pub fn sync(root: &Path) -> Result<SyncReport, Error> {
    let (skills, mut invalid) = discover_skills(root)?;
    invalid.extend(obstacles(root, &skills)?);
    if !invalid.is_empty() {
        return Err(Error::InvalidSource { findings: invalid });
    }
    let mut report = SyncReport::default();
    report.findings.extend(instructions::check_agents_md(root)?);
    match instructions::read_claude_md(root)? {
        ClaudeMd::Correct => {}
        ClaudeMd::Missing => {
            write(root, Path::new(CLAUDE_MD), CLAUDE_MD_CONTENT.as_bytes())?;
            report.written.push(PathBuf::from(CLAUDE_MD));
        }
        ClaudeMd::Other => report.findings.push(Finding::ClaudeMdNotAnImport),
    }
    for change in compare(root, &skills, &BTreeSet::new())? {
        match (change.finding, change.source) {
            (
                Finding::GeneratedMissing { path } | Finding::GeneratedDiffers { path },
                Some(source),
            ) => {
                let bytes = fs::read(root.join(&source)).map_err(|e| Error::io(&source, e))?;
                write(root, &path, &bytes)?;
                report.written.push(path);
            }
            (Finding::GeneratedStale { path }, _) => {
                let full = root.join(&path);
                fs::remove_file(&full).map_err(|e| Error::io(&full, e))?;
                remove_empty_parents(root, &path)?;
                report.removed.push(path);
            }
            (other, _) => report.findings.push(other),
        }
    }
    Ok(report)
}

/// What stands in the way of the sync: every link on the way to a file it
/// writes or removes, and everything that is a file instead of a directory or
/// the other way around.
fn obstacles(root: &Path, skills: &[Skill]) -> Result<Vec<Finding>, Error> {
    let copy = Path::new(CLAUDE_SKILLS_DIR);
    let mut found = Vec::new();
    // Returns whether there is a directory whose content can be looked at.
    let mut look = |path: PathBuf, wants_directory: bool| {
        let Ok(about) = fs::symlink_metadata(root.join(&path)) else {
            return false;
        };
        if about.is_symlink() {
            found.push(Finding::Link { path });
        } else if about.is_dir() != wants_directory {
            found.push(Finding::InTheWay { path });
        } else {
            return wants_directory;
        }
        false
    };
    look(PathBuf::from(CLAUDE_MD), false);
    // The outermost first: what is below a link is not looked at.
    let above: Vec<&Path> = copy.ancestors().filter(|p| *p != Path::new("")).collect();
    if above
        .iter()
        .rev()
        .all(|path| look(path.to_path_buf(), true))
    {
        for skill in skills {
            let directory = copy.join(&skill.name);
            if look(directory.clone(), true) {
                let mut files: BTreeSet<PathBuf> = skill.files.iter().cloned().collect();
                files.extend(list_files(root, &directory)?);
                for file in files {
                    look(directory.join(file), false);
                }
            }
        }
    }
    Ok(found)
}

struct Change {
    finding: Finding,
    source: Option<PathBuf>,
}

fn compare(
    root: &Path,
    skills: &[Skill],
    invalid_names: &BTreeSet<String>,
) -> Result<Vec<Change>, Error> {
    let mut changes = Vec::new();
    let target_root = Path::new(CLAUDE_SKILLS_DIR);
    for skill in skills {
        let source_dir = Path::new(SKILLS_SOURCE_DIR).join(&skill.name);
        let target_dir = target_root.join(&skill.name);
        for file in &skill.files {
            let source = source_dir.join(file);
            let target = target_dir.join(file);
            let expected = fs::read(root.join(&source)).map_err(|e| Error::io(&source, e))?;
            let finding = match fs::read(root.join(&target)) {
                Ok(actual) if actual == expected => continue,
                Ok(_) => Finding::GeneratedDiffers { path: target },
                Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                    Finding::GeneratedMissing { path: target }
                }
                Err(e) => return Err(Error::io(target, e)),
            };
            changes.push(Change {
                finding,
                source: Some(source),
            });
        }
        let expected: BTreeSet<&PathBuf> = skill.files.iter().collect();
        for file in list_files(root, &target_dir)? {
            if !expected.contains(&file) {
                changes.push(Change {
                    finding: Finding::GeneratedStale {
                        path: target_dir.join(file),
                    },
                    source: None,
                });
            }
        }
    }
    let known: BTreeSet<&str> = skills.iter().map(|s| s.name.as_str()).collect();
    if root.join(target_root).is_dir() {
        for name in sorted_entries(&root.join(target_root))? {
            if !known.contains(name.as_str()) && !invalid_names.contains(&name) {
                changes.push(Change {
                    finding: Finding::SkillWithoutSource {
                        dir: target_root.join(name),
                    },
                    source: None,
                });
            }
        }
    }
    Ok(changes)
}

fn invalid_skill_names(findings: &[Finding]) -> BTreeSet<String> {
    findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::InvalidSkill { dir, .. } => dir
                .file_name()
                .map(|name| name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect()
}

/// Files under `dir` (relative to `root`), relative to `dir`, sorted.
fn list_files(root: &Path, dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut out = Vec::new();
    let full = root.join(dir);
    if full.is_dir() {
        walk(&full, Path::new(""), &mut out)?;
    }
    Ok(out)
}

fn walk(base: &Path, relative: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    for name in sorted_entries(&base.join(relative))? {
        let path = relative.join(name);
        let full = base.join(&path);
        let kind = fs::symlink_metadata(&full).map_err(|e| Error::io(&full, e))?;
        if kind.is_dir() {
            walk(base, &path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

fn write(root: &Path, relative: &Path, bytes: &[u8]) -> Result<(), Error> {
    let full = root.join(relative);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
    }
    fs::write(&full, bytes).map_err(|e| Error::io(&full, e))
}

fn remove_empty_parents(root: &Path, relative: &Path) -> Result<(), Error> {
    let stop = root.join(CLAUDE_SKILLS_DIR);
    let mut current = root.join(relative);
    while let Some(parent) = current.parent() {
        if parent == stop || !parent.starts_with(&stop) {
            break;
        }
        if fs::read_dir(parent)
            .map_err(|e| Error::io(parent, e))?
            .next()
            .is_some()
        {
            break;
        }
        fs::remove_dir(parent).map_err(|e| Error::io(parent, e))?;
        current = parent.to_path_buf();
    }
    Ok(())
}
