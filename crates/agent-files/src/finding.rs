use std::fmt;
use std::path::PathBuf;

use crate::shown::shown;

/// One problem with the agent files, with what to do about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// `AGENTS.md` does not exist.
    AgentsMdMissing,
    /// `AGENTS.md` is larger than some agents read.
    AgentsMdTooLarge {
        /// Its size in bytes.
        bytes: u64,
    },
    /// `CLAUDE.md` does not exist.
    ClaudeMdMissing,
    /// `CLAUDE.md` holds something other than the import of `AGENTS.md`.
    ClaudeMdNotAnImport,
    /// A link stands where the sync writes. Writing would change what the link
    /// leads to.
    Link {
        /// The link, relative to the root.
        path: PathBuf,
    },
    /// A file stands where the sync needs a directory, or a directory where it
    /// writes a file.
    InTheWay {
        /// What stands there, relative to the root.
        path: PathBuf,
    },
    /// A skill in the source is not valid.
    InvalidSkill {
        /// The skill directory, relative to the root.
        dir: PathBuf,
        /// The file of the skill that is at fault, relative to its directory;
        /// `None` when it is the skill as a whole.
        file: Option<PathBuf>,
        /// What is wrong.
        reason: String,
    },
    /// A generated file does not exist.
    GeneratedMissing {
        /// The file, relative to the root.
        path: PathBuf,
    },
    /// A generated file differs from its source.
    GeneratedDiffers {
        /// The file, relative to the root.
        path: PathBuf,
    },
    /// A file in a generated skill has no source file.
    GeneratedStale {
        /// The file, relative to the root.
        path: PathBuf,
    },
    /// A skill exists only in an agent-specific directory.
    SkillWithoutSource {
        /// The skill directory, relative to the root.
        dir: PathBuf,
    },
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AgentsMdMissing => {
                write!(f, "AGENTS.md is missing: it is the only instruction file")
            }
            Self::AgentsMdTooLarge { bytes } => write!(
                f,
                "AGENTS.md has {bytes} bytes, more than the {} some agents read: \
                 move procedures into skills",
                crate::AGENTS_MD_MAX_BYTES
            ),
            Self::ClaudeMdMissing => {
                write!(f, "CLAUDE.md is missing: run the sync to create it")
            }
            Self::ClaudeMdNotAnImport => write!(
                f,
                "CLAUDE.md must contain only `@AGENTS.md`: move its content into AGENTS.md"
            ),
            Self::Link { path } => write!(
                f,
                "{} is a symbolic link, and the sync writes only plain files: remove the link, then run the sync",
                shown(path)
            ),
            Self::InTheWay { path } => write!(
                f,
                "{} is a file where a directory belongs, or the other way around: move it away, then run the sync",
                shown(path)
            ),
            Self::InvalidSkill { dir, file, reason } => {
                let at = file.as_ref().map(|file| dir.join(file));
                write!(f, "{}: {reason}", shown(at.as_ref().unwrap_or(dir)))
            }
            Self::GeneratedMissing { path } => {
                write!(f, "{} is missing: run the sync", shown(path))
            }
            Self::GeneratedDiffers { path } => write!(
                f,
                "{} differs from its source: edit the source under .agents/skills, then run the sync",
                shown(path)
            ),
            Self::GeneratedStale { path } => write!(
                f,
                "{} has no source file: move it to .agents/skills to keep it; the sync removes it",
                shown(path)
            ),
            Self::SkillWithoutSource { dir } => write!(
                f,
                "{} has no source: move it to .agents/skills and run the sync",
                shown(dir)
            ),
        }
    }
}
