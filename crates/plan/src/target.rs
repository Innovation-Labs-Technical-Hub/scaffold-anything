use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use scaffold_tree::{TreePath, check_name};

use crate::disk::{self, Found};
use crate::record::RECORD_FILE;
use crate::spelling::refuse_rewritten_names;
use crate::staging::{self, Staging};
use crate::{PlanError, Record, journal};

/// Where the answers are stored in a project.
pub const ANSWERS_FILE: &str = ".scaffold/answers.toml";
const STATE_DIRECTORY: &str = ".scaffold";
const GIT: &str = ".git";
/// How many entries an error names.
const NAMED: usize = 5;

/// A directory the tool may write a project into.
#[derive(Debug, Clone)]
pub struct Target {
    pub(crate) root: PathBuf,
    /// The outermost directory that has to be created; `root` when it exists.
    pub(crate) outermost: PathBuf,
    state: State,
    repository: Option<PathBuf>,
}

/// What the target is now.
#[derive(Debug, Clone)]
pub enum State {
    /// There is nothing at the path.
    Missing,
    /// An empty directory.
    Empty,
    /// A directory with nothing but `.git`.
    Repository,
    /// A project the tool generated.
    Project(Box<Project>),
    /// A directory a run was changing when it was killed. [`restore`] puts it
    /// back; until then nothing else can be said about it.
    Unfinished,
}

/// What the tool recorded in a project.
#[derive(Debug, Clone)]
pub struct Project {
    /// The stored answers, as text.
    pub answers: String,
    /// The files the tool wrote.
    pub record: Record,
    /// The two files this was read from, with their content.
    pub(crate) seen: Vec<(TreePath, Found)>,
}

/// How a file differs from what the tool wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drift {
    /// It has other content.
    Edited,
    /// It is gone.
    Deleted,
}

impl Project {
    /// Whether this is the text the tool wrote as the stored answers.
    #[must_use]
    pub fn is_written_answers(&self, text: &str) -> bool {
        let hash = disk::hash(text.as_bytes());
        self.record
            .iter()
            .any(|(path, recorded)| path.as_str() == ANSWERS_FILE && recorded.sha256 == hash)
    }

    /// The files that are not as the tool wrote them.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be read.
    pub fn drift(&self, root: &Path) -> Result<Vec<(TreePath, Drift)>, PlanError> {
        let mut drift = Vec::new();
        for (path, recorded) in self.record.iter() {
            match disk::look(&path.under(root))? {
                Found::File(now) if now == recorded.sha256 => {}
                Found::Nothing => drift.push((path.clone(), Drift::Deleted)),
                _ => drift.push((path.clone(), Drift::Edited)),
            }
        }
        Ok(drift)
    }
}

impl Target {
    /// Looks at the directory, changing nothing.
    ///
    /// # Errors
    ///
    /// Refuses everything the tool must not write into.
    pub fn inspect(path: &Path) -> Result<Self, PlanError> {
        let (root, outermost) = locate(path)?;
        let state = if root.exists() {
            classify(&root)?
        } else {
            State::Missing
        };
        let repository = outermost
            .ancestors()
            .skip(1)
            .find(|directory| directory.join(GIT).exists())
            .map(Path::to_path_buf);
        Ok(Self {
            root,
            outermost,
            state,
            repository,
        })
    }

    /// The directory, absolute and without links.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.root
    }

    /// What the directory is.
    #[must_use]
    pub fn state(&self) -> &State {
        &self.state
    }

    /// The Git repository the directory lies in, when it is not its own.
    #[must_use]
    pub fn enclosing_repository(&self) -> Option<&Path> {
        self.repository.as_deref()
    }
}

/// Undoes what a killed run changed in the target. Returns the files that were
/// changed again since; they are kept as they are.
///
/// # Errors
///
/// Fails when another run is alive, or the system refuses. It can be repeated.
pub fn restore(target: &Target) -> Result<Vec<PathBuf>, PlanError> {
    let staging = Staging::open(&staging::inside(&target.root))?;
    if !staging.journal().exists() {
        // The run was still alive a moment ago, and has ended well.
        staging.discard();
        return Ok(Vec::new());
    }
    let kept = journal::undo(&target.root, &staging)?;
    staging.discard();
    Ok(kept)
}

/// The full path of the target, and the outermost directory on the way to it
/// that does not exist yet.
fn locate(path: &Path) -> Result<(PathBuf, PathBuf), PlanError> {
    refuse_rewritten_names(path)?;
    let absolute = std::path::absolute(path).map_err(PlanError::io("find", path))?;
    let mut existing = absolute.as_path();
    while let Err(error) = fs::symlink_metadata(existing) {
        let up = existing
            .parent()
            .filter(|_| error.kind() == io::ErrorKind::NotFound);
        let Some(up) = up else {
            return Err(PlanError::io("look at", existing)(error));
        };
        existing = up;
    }
    let real = fs::canonicalize(existing).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => PlanError::DanglingLink {
            path: existing.to_path_buf(),
        },
        _ => PlanError::io("find", existing)(error),
    })?;
    if !real.is_dir() {
        return Err(PlanError::NotADirectory { path: real });
    }
    let mut root = real.clone();
    let mut outermost = None;
    // What is left names directories to create.
    for part in absolute.strip_prefix(existing).unwrap_or(Path::new("")) {
        let name = part.to_string_lossy();
        check_name(&name).map_err(|problem| PlanError::Name {
            name: name.escape_debug().to_string(),
            problem,
        })?;
        root.push(part);
        outermost.get_or_insert_with(|| root.clone());
    }
    let outermost = outermost.unwrap_or(real);
    Ok((root, outermost))
}

fn classify(root: &Path) -> Result<State, PlanError> {
    let staging = staging::inside(root);
    if staging::has_journal(&staging) {
        if staging::is_busy(&staging) {
            return Err(PlanError::Busy { staging });
        }
        let is_ours = staging::may_use(&staging);
        // The run may have ended just now, before it was found not to be busy.
        if staging::has_journal(&staging) {
            return match is_ours {
                Ok(true) => Ok(State::Unfinished),
                Ok(false) => Err(PlanError::ForeignStaging { staging }),
                Err(error) => Err(PlanError::io("look at", &staging)(error)),
            };
        }
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(root).map_err(PlanError::io("read", root))? {
        let entry = entry.map_err(PlanError::io("read", root))?;
        // A killed run can leave its staging directory, and somebody can have put
        // a file into it. The next run uses it and keeps that file.
        if entry.path() != staging || !staging::may_use(&staging).unwrap_or(false) {
            names.push(entry.file_name());
        }
    }
    names.sort();
    if names.is_empty() {
        return Ok(State::Empty);
    }
    if names == [GIT] {
        return Ok(State::Repository);
    }
    if names.iter().any(|name| name == STATE_DIRECTORY) {
        return project(root).map(|project| State::Project(Box::new(project)));
    }
    Err(PlanError::NotEmpty {
        directory: root.to_path_buf(),
        entries: names
            .iter()
            .take(NAMED)
            .map(|name| name.to_string_lossy().escape_debug().to_string())
            .collect(),
        more: names.len().saturating_sub(NAMED),
    })
}

fn project(root: &Path) -> Result<Project, PlanError> {
    let read = |name: &str| -> Result<String, PlanError> {
        let file = root.join(name);
        let bad = |reason: String| PlanError::BadState {
            file: file.clone(),
            reason,
        };
        for path in [&root.join(STATE_DIRECTORY), &file] {
            if path.is_symlink() {
                return Err(bad("it is a symbolic link".to_owned()));
            }
        }
        if !file.is_file() {
            return Err(bad("it is missing or not a file".to_owned()));
        }
        fs::read_to_string(&file).map_err(|error| bad(error.to_string()))
    };
    let answers = read(ANSWERS_FILE)?;
    let text = read(RECORD_FILE)?;
    let record = Record::parse(&text).map_err(|reason| PlanError::BadState {
        file: root.join(RECORD_FILE),
        reason,
    })?;
    let mut seen = Vec::new();
    for (name, text) in [(ANSWERS_FILE, &answers), (RECORD_FILE, &text)] {
        let path = TreePath::new(name).map_err(PlanError::Path)?;
        seen.push((path, Found::File(disk::hash(text.as_bytes()))));
    }
    Ok(Project {
        answers,
        record,
        seen,
    })
}
