//! Discovery and validation of the skill sources under `.agents/skills/`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::frontmatter;
use crate::{Error, Finding, SKILLS_SOURCE_DIR};

const SKILL_FILE: &str = "SKILL.md";
const NAME_MAX_CHARS: usize = 64;
const DESCRIPTION_MAX_CHARS: usize = 1024;

/// One skill in the source directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    /// The skill name, equal to its directory name.
    pub name: String,
    /// When an agent should use the skill.
    pub description: String,
    /// Files of the skill relative to its directory, sorted, `SKILL.md` included.
    pub files: Vec<PathBuf>,
}

/// Reads every skill under `.agents/skills/` of `root`, sorted by name.
///
/// Skills with problems are returned as findings next to the valid ones, so a
/// caller can report every problem at once. A missing source directory means
/// there are no skills.
///
/// # Errors
///
/// Returns an error when a directory or file cannot be read.
pub fn discover_skills(root: &Path) -> Result<(Vec<Skill>, Vec<Finding>), Error> {
    let source = root.join(SKILLS_SOURCE_DIR);
    let mut skills = Vec::new();
    let mut findings = Vec::new();
    if !source.is_dir() {
        return Ok((skills, findings));
    }
    for dir_name in sorted_entries(&source)? {
        let dir = source.join(&dir_name);
        let relative = Path::new(SKILLS_SOURCE_DIR).join(&dir_name);
        if dir_name.starts_with('.') {
            continue;
        }
        let kind = fs::symlink_metadata(&dir).map_err(|e| Error::io(&dir, e))?;
        if !kind.is_dir() {
            findings.push(invalid(
                &relative,
                None,
                "is not a directory; a skill is a directory".into(),
            ));
            continue;
        }
        match read_skill(&dir, &dir_name) {
            Ok(skill) => skills.push(skill),
            Err(SkillProblem::Invalid { file, reason }) => {
                findings.push(invalid(&relative, file, reason));
            }
            Err(SkillProblem::Io(error)) => return Err(error),
        }
    }
    Ok((skills, findings))
}

enum SkillProblem {
    Invalid {
        /// The file at fault, relative to the skill directory.
        file: Option<PathBuf>,
        reason: String,
    },
    Io(Error),
}

impl SkillProblem {
    fn skill(reason: impl Into<String>) -> Self {
        Self::Invalid {
            file: None,
            reason: reason.into(),
        }
    }

    fn file(file: impl Into<PathBuf>, reason: impl Into<String>) -> Self {
        Self::Invalid {
            file: Some(file.into()),
            reason: reason.into(),
        }
    }
}

impl From<Error> for SkillProblem {
    fn from(error: Error) -> Self {
        Self::Io(error)
    }
}

fn read_skill(dir: &Path, dir_name: &str) -> Result<Skill, SkillProblem> {
    let skill_md = dir.join(SKILL_FILE);
    if !skill_md.is_file() {
        return Err(SkillProblem::skill("has no SKILL.md"));
    }
    let text = fs::read_to_string(&skill_md).map_err(|e| Error::io(&skill_md, e))?;
    let in_skill_file = |reason: &str| SkillProblem::file(SKILL_FILE, reason);
    let front = frontmatter::parse(&text).map_err(|reason| in_skill_file(&reason))?;
    let name = front.name.ok_or_else(|| in_skill_file("has no `name`"))?;
    if name != dir_name {
        let reason = format!("the name `{name}` must equal the directory name `{dir_name}`");
        return Err(SkillProblem::file(SKILL_FILE, reason));
    }
    // From here on the directory has the name too: both are at fault.
    check_name(&name).map_err(SkillProblem::skill)?;
    let description = front
        .description
        .filter(|d| !d.trim().is_empty())
        .ok_or_else(|| in_skill_file("has no `description`"))?;
    if description.chars().count() > DESCRIPTION_MAX_CHARS {
        return Err(SkillProblem::file(
            SKILL_FILE,
            format!("the description is longer than {DESCRIPTION_MAX_CHARS} characters"),
        ));
    }
    let mut files = Vec::new();
    collect_files(dir, Path::new(""), &mut files)?;
    Ok(Skill {
        name,
        description,
        files,
    })
}

fn check_name(name: &str) -> Result<(), String> {
    let allowed = name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if name.is_empty()
        || name.chars().count() > NAME_MAX_CHARS
        || !allowed
        || name.starts_with('-')
        || name.ends_with('-')
        || name.contains("--")
    {
        return Err(format!(
            "the name `{name}` must be 1 to {NAME_MAX_CHARS} lowercase letters, digits and single hyphens"
        ));
    }
    Ok(())
}

fn collect_files(base: &Path, relative: &Path, out: &mut Vec<PathBuf>) -> Result<(), SkillProblem> {
    let dir = base.join(relative);
    for entry in sorted_entries(&dir)? {
        let path = relative.join(&entry);
        let full = base.join(&path);
        let kind = fs::symlink_metadata(&full).map_err(|e| Error::io(&full, e))?;
        if kind.is_symlink() {
            return Err(SkillProblem::file(
                path,
                "is a symbolic link; skills hold plain files only",
            ));
        } else if kind.is_dir() {
            collect_files(base, &path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

pub(crate) fn sorted_entries(dir: &Path) -> Result<Vec<String>, Error> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| Error::io(dir, e))? {
        let entry = entry.map_err(|e| Error::io(dir, e))?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

fn invalid(dir: &Path, file: Option<PathBuf>, reason: String) -> Finding {
    Finding::InvalidSkill {
        dir: dir.to_path_buf(),
        file,
        reason,
    }
}
