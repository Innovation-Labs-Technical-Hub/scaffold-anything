use std::collections::{BTreeMap, BTreeSet};

use scaffold_tree::{File, Tree, TreePath};

use crate::disk::{self, Found, hash};
use crate::journal::free_name;
use crate::record::RECORD_FILE;
use crate::{ANSWERS_FILE, PlanError, Record, Recorded, State, Target};

/// Ends the name of the new version of a file the user changed.
const NEW_VERSION: &str = ".scaffold-new";

/// What happens to a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Change {
    /// It does not exist and is written.
    Create,
    /// The tool wrote it, nobody changed it, and it is replaced.
    Update,
    /// The tool wrote it, nobody changed it, and it is not needed any more.
    Remove,
    /// The user changed it. It is kept, and the new version is written next
    /// to it.
    Conflict,
    /// The user changed it and the tool does not need it any more. It is kept.
    Orphan,
    /// It already has the right content.
    Unchanged,
}

/// One file of a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The file.
    pub path: TreePath,
    /// What happens to it.
    pub change: Change,
    /// For a conflict: where the new version is.
    pub new_version: Option<TreePath>,
}

/// A file to put in place, or to move away.
#[derive(Debug)]
pub(crate) struct Write {
    pub(crate) path: TreePath,
    pub(crate) had: Option<String>,
    pub(crate) file: Option<File>,
}

/// Everything one run would do to a target.
#[derive(Debug)]
pub struct Plan {
    pub(crate) target: Target,
    pub(crate) writes: Vec<Write>,
    entries: Vec<Entry>,
    /// Everything that was looked at, and what was there.
    seen: Vec<(TreePath, Found)>,
}

impl Plan {
    /// Compares the target with the files it should have. Changes nothing.
    ///
    /// The desired files have to come from the answers stored in the target. An
    /// edit of that file is one of its form, and it is kept without a conflict.
    ///
    /// # Errors
    ///
    /// Fails when the project cannot be read, a link stands where it has a
    /// directory, or an interrupted run has to be undone first.
    pub fn new(target: &Target, desired: &Tree) -> Result<Self, PlanError> {
        let nothing = Record::default();
        let recorded = match target.state() {
            State::Unfinished => {
                return Err(PlanError::Unfinished {
                    directory: target.root.clone(),
                });
            }
            State::Project(project) => &project.record,
            State::Missing | State::Empty | State::Repository => &nothing,
        };
        let mut plan = Self {
            target: target.clone(),
            writes: Vec::new(),
            entries: Vec::new(),
            seen: Vec::new(),
        };
        if let State::Project(project) = target.state() {
            // They were read before; the plan is only right for these.
            plan.seen.extend(project.seen.iter().cloned());
            plan.check_seen()?;
        }
        let mut record = BTreeMap::new();
        let desired_paths = desired.iter().map(|(path, _)| path);
        let paths: BTreeSet<&TreePath> = recorded.0.keys().chain(desired_paths).collect();
        for path in paths {
            let before = recorded.0.get(path);
            if let Some(after) = plan.compare(path, before, desired.get(path))? {
                record.insert(path.clone(), after);
            }
        }
        plan.record(&Record(record))?;
        Ok(plan)
    }

    /// Makes sure that the target still is what the plan was made for. Two
    /// runs can plan at the same time; the second one to write finds out here.
    pub(crate) fn check_seen(&self) -> Result<(), PlanError> {
        for (path, seen) in &self.seen {
            let path = path.under(&self.target.root);
            if disk::look(&path)? != *seen {
                return Err(PlanError::ChangedMeanwhile { path });
            }
        }
        Ok(())
    }

    /// Every file, ordered by path, the tool's own record last.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The target of the plan.
    #[must_use]
    pub fn target(&self) -> &Target {
        &self.target
    }

    /// Whether applying the plan would write nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.writes.is_empty()
    }

    /// Decides about one file and returns what is recorded about it afterwards.
    fn compare(
        &mut self,
        path: &TreePath,
        before: Option<&Recorded>,
        desired: Option<&File>,
    ) -> Result<Option<Recorded>, PlanError> {
        let root = self.target.root.clone();
        disk::refuse_links(&root, path)?;
        let found = disk::look(&path.under(&root))?;
        if found != Found::Nothing && !matches!(self.target.state(), State::Project(_)) {
            // There was no such file when the target was accepted.
            return Err(PlanError::ChangedMeanwhile {
                path: path.under(&root),
            });
        }
        self.seen.push((path.clone(), found.clone()));
        let now = match &found {
            Found::File(hash) => Some(hash),
            _ => None,
        };
        let is_untouched = now.is_some() && now == before.map(|before| &before.sha256);
        let Some(file) = desired else {
            match found {
                Found::Nothing => {}
                _ if is_untouched => self.push(path, Change::Remove, now.cloned(), None),
                _ => self.push(path, Change::Orphan, None, None),
            }
            return Ok(None);
        };
        let wanted = hash(&file.bytes);
        let after = Some(Recorded {
            sha256: wanted.clone(),
            module: file.owner.clone(),
        });
        if now == Some(&wanted) {
            self.push(path, Change::Unchanged, None, None);
        } else if found == Found::Nothing {
            self.push(path, Change::Create, None, Some(file));
        } else if is_untouched {
            self.push(path, Change::Update, now.cloned(), Some(file));
        } else if now.is_some() && path.as_str() == ANSWERS_FILE {
            // Still recorded as it was written, which tells later runs that the
            // answers are the same.
            self.push(path, Change::Unchanged, None, None);
            return Ok(before.cloned());
        } else {
            let beside = free_name(&root, path, NEW_VERSION, &wanted)?;
            if !beside.exists {
                self.writes.push(Write {
                    path: beside.path.clone(),
                    had: None,
                    file: Some(file.clone()),
                });
            }
            self.entries.push(Entry {
                path: path.clone(),
                change: Change::Conflict,
                new_version: Some(beside.path),
            });
            // The user's file never becomes the tool's own output.
            return Ok(before.cloned());
        }
        Ok(after)
    }

    /// Adds the record itself, which is written last.
    fn record(&mut self, record: &Record) -> Result<(), PlanError> {
        let path = TreePath::new(RECORD_FILE).map_err(PlanError::Path)?;
        let file = File {
            bytes: record.to_text().into_bytes(),
            executable: false,
            owner: String::new(),
        };
        disk::refuse_links(&self.target.root, &path)?;
        let found = disk::look(&path.under(&self.target.root))?;
        self.seen.push((path.clone(), found.clone()));
        match found {
            Found::Nothing => self.push(&path, Change::Create, None, Some(&file)),
            Found::File(now) if now == hash(&file.bytes) => {
                self.push(&path, Change::Unchanged, None, None);
            }
            Found::File(now) => self.push(&path, Change::Update, Some(now), Some(&file)),
            Found::Directory | Found::Other => {
                return Err(PlanError::InTheWay {
                    path: path.under(&self.target.root),
                });
            }
        }
        Ok(())
    }

    fn push(&mut self, path: &TreePath, change: Change, had: Option<String>, file: Option<&File>) {
        if had.is_some() || file.is_some() {
            self.writes.push(Write {
                path: path.clone(),
                had,
                file: file.cloned(),
            });
        }
        self.entries.push(Entry {
            path: path.clone(),
            change,
            new_version: None,
        });
    }
}
