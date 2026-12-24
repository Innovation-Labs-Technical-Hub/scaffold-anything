//! Generates and checks the files coding agents read, from one source.
//!
//! The source is `AGENTS.md` and the skills under `.agents/skills/<name>/`.
//! Three of the four supported agents read those paths directly. Claude Code reads
//! `CLAUDE.md` and `.claude/skills/`, so this crate keeps `CLAUDE.md` an import
//! of `AGENTS.md` and `.claude/skills/` a generated copy of the skills.
//!
//! The same code serves this repository and the projects the tool generates.

mod error;
mod finding;
mod frontmatter;
mod instructions;
mod shown;
mod skills;
mod sync;

pub use error::Error;
pub use finding::Finding;
pub use shown::shown;
pub use skills::{Skill, discover_skills};
pub use sync::{SyncReport, check, sync};

/// Directory that holds the one source of every skill, relative to the root.
pub const SKILLS_SOURCE_DIR: &str = ".agents/skills";

/// Directory Claude Code reads skills from, relative to the root. Generated.
pub const CLAUDE_SKILLS_DIR: &str = ".claude/skills";

/// The only instruction file. Every agent reads it, directly or by import.
pub const AGENTS_MD: &str = "AGENTS.md";

/// Claude Code's instruction file, which only imports `AGENTS.md`.
pub const CLAUDE_MD: &str = "CLAUDE.md";

/// The exact content of `CLAUDE.md`.
pub const CLAUDE_MD_CONTENT: &str = "@AGENTS.md\n";

/// Codex stops reading project instructions past this many bytes by default.
pub const AGENTS_MD_MAX_BYTES: u64 = 32 * 1024;
