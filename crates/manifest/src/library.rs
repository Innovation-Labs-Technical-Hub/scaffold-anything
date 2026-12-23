use std::collections::BTreeMap;

use scaffold_merge::Format;

use crate::validate;
use crate::{Content, Manifest, Module, Problem, SharedFile};

const MANIFEST: &str = "module.toml";
const NOTICE: &str = "THIRD_PARTY.md";
const NOTICES_FILE: &str = "THIRD_PARTY_NOTICES.md";
const README: &str = "README.md";
const PRINCIPLES_DIR: &str = ".principles";
const SKILLS_DIR: &str = ".agents/skills";

/// One file of the module sources, with `/` between the names of its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Its path relative to the source directory.
    pub path: String,
    /// Its content.
    pub bytes: Vec<u8>,
}

/// Every module the engine can compose, by id.
#[derive(Debug, Clone, Default)]
pub struct Library {
    modules: BTreeMap<String, Module>,
}

impl Library {
    /// Reads and validates modules from their files.
    ///
    /// # Errors
    ///
    /// Returns every problem of every module, sorted.
    pub fn from_files(files: &[SourceFile]) -> Result<Self, Vec<Problem>> {
        let mut problems = Vec::new();
        let mut directories: BTreeMap<String, Vec<(&str, &SourceFile)>> = files
            .iter()
            .filter_map(|file| file.path.strip_suffix(MANIFEST)?.strip_suffix('/'))
            .map(|directory| (directory.to_owned(), Vec::new()))
            .collect();
        for file in files {
            let home = directories
                .iter_mut()
                .filter_map(|(directory, files)| {
                    let rest = file.path.strip_prefix(directory.as_str())?;
                    Some((files, rest.strip_prefix('/')?))
                })
                .min_by_key(|(_, rest)| rest.len());
            match home {
                Some((files, rest)) => files.push((rest, file)),
                None => problems.push(Problem::new(&file.path, "belongs to no module")),
            }
        }
        let mut library = Self::default();
        for (directory, files) in directories {
            match read_module(&directory, &files) {
                Ok(module) => {
                    library.modules.insert(module.id().to_owned(), module);
                }
                Err(found) => problems.extend(found),
            }
        }
        problems.extend(validate::relations(&library));
        if problems.is_empty() {
            Ok(library)
        } else {
            problems.sort();
            Err(problems)
        }
    }

    /// The module with this id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Module> {
        self.modules.get(id)
    }

    /// Every module, ordered by id.
    pub fn iter(&self) -> impl Iterator<Item = &Module> {
        self.modules.values()
    }
}

fn read_module(directory: &str, files: &[(&str, &SourceFile)]) -> Result<Module, Vec<Problem>> {
    let place = |path: &str| format!("{directory}/{path}");
    let problem = |path: &str, message: &str| vec![Problem::new(place(path), message)];
    let text = files
        .iter()
        .find(|(path, _)| *path == MANIFEST)
        .and_then(|(_, file)| std::str::from_utf8(&file.bytes).ok())
        .ok_or_else(|| problem(MANIFEST, "is not UTF-8 text"))?;
    let manifest: Manifest =
        toml::from_str(text).map_err(|error| problem(MANIFEST, error.to_string().trim()))?;

    let mut module = Module {
        files: BTreeMap::new(),
        project_files: BTreeMap::new(),
        shared: Vec::new(),
        without_lock: None,
        manifest,
    };
    let mut fragments = BTreeMap::new();
    let mut problems = Vec::new();
    for (path, file) in files {
        let content = |executable| Content {
            bytes: file.bytes.clone(),
            executable,
        };
        if let Some(below) = path.strip_prefix("files/") {
            let executable = module
                .manifest
                .placement
                .executable
                .iter()
                .any(|e| e == below);
            module.files.insert(below.to_owned(), content(executable));
        } else if let Some(below) = path.strip_prefix("project/") {
            module
                .project_files
                .insert(below.to_owned(), content(false));
        } else if let Some(name) = path.strip_prefix("principles/") {
            module
                .project_files
                .insert(format!("{PRINCIPLES_DIR}/{name}"), content(false));
        } else if let Some(below) = path.strip_prefix("skills/") {
            module
                .project_files
                .insert(format!("{SKILLS_DIR}/{below}"), content(false));
        } else if path.starts_with("contrib/") || *path == NOTICE {
            match std::str::from_utf8(&file.bytes) {
                Ok(text) => {
                    fragments.insert((*path).to_owned(), text.to_owned());
                }
                Err(_) => problems.push(Problem::new(place(path), "is not UTF-8 text")),
            }
        } else if *path != MANIFEST {
            problems.push(Problem::new(
                place(path),
                "is in no known part of a module: files/, project/, contrib/, principles/, skills/ or THIRD_PARTY.md",
            ));
        }
    }
    if let Some(text) = fragments.remove(NOTICE) {
        let notices = sections(NOTICES_FILE, text, NOTICE.to_owned());
        module.shared.push(notices);
    }
    for part in &module.manifest.contribute {
        match fragments.remove(&part.fragment) {
            Some(text) => module.shared.push(SharedFile {
                file: part.file.clone(),
                format: part.format.clone(),
                text,
                source: part.fragment.clone(),
            }),
            None => problems.push(Problem::new(
                place(MANIFEST),
                format!("`{}` is contributed twice or does not exist", part.fragment),
            )),
        }
    }
    if let Some(lock) = &module.manifest.lock {
        match fragments.remove(&lock.without) {
            Some(text) => {
                let source = lock.without.clone();
                module.without_lock = Some(sections(README, text, source));
            }
            None => problems.push(Problem::new(
                place(MANIFEST),
                format!("`{}` does not exist", lock.without),
            )),
        }
    }
    problems.extend(
        fragments
            .keys()
            .map(|path| Problem::new(place(path), "is not used by any `[[contribute]]`")),
    );
    problems.extend(validate::module(directory, &module));
    if problems.is_empty() {
        Ok(module)
    } else {
        Err(problems)
    }
}

/// A part of a Markdown file that is merged by its sections.
fn sections(file: &str, text: String, source: String) -> SharedFile {
    SharedFile {
        file: file.to_owned(),
        format: "markdown-sections".to_owned(),
        text,
        source,
    }
}

/// Whether `format` can read `text`; formats without a merger are not read.
pub(crate) fn parses(format: &str, text: &str) -> Result<(), String> {
    let Some(format) = Format::from_id(format) else {
        return Ok(());
    };
    let alone = [scaffold_merge::Fragment { module: "", text }];
    match scaffold_merge::merge(format, &alone) {
        Ok(_) => Ok(()),
        Err(scaffold_merge::MergeError::Invalid { reason, .. }) => Err(reason),
        Err(other) => Err(other.to_string()),
    }
}
