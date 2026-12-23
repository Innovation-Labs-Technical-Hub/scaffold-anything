use scaffold_answers::{Answers, Generator, Slug};
use scaffold_catalog::Catalog;
use scaffold_manifest::{Content, Library, Problem, SourceFile};
use scaffold_questions::{Answered, Coverage, QuestionTree};
use scaffold_render::{Identity, Leftover};
use scaffold_tree::{File, Tree, TreePath};
use sha2::{Digest, Sha256};

use crate::layout::fill_root;
use crate::placement::{self, Placed};
use crate::sharing::{Part, Shared};
use crate::{ComposeError, documents};

/// Where the answers are stored in a project.
const ANSWERS_FILE: &str = ".scaffold/answers.toml";
/// The owner of files no module wrote.
const ENGINE: &str = "scaffold";

/// The catalog and the modules of one version of the tool, checked and ready.
#[derive(Debug)]
pub struct Engine {
    catalog: Catalog,
    library: Library,
    coverage: Coverage,
    generator: Generator,
}

impl Engine {
    /// Reads the sources, given relative to a directory with `catalog/` and
    /// `modules/`, and checks them. `version` is the version of the tool.
    ///
    /// # Errors
    ///
    /// Returns every problem found: files that cannot be read, modules that
    /// break a rule, versions that are not pinned, options that are not tested.
    pub fn load(files: &[SourceFile], version: &str) -> Result<Self, Vec<Problem>> {
        let below = |directory: &str| -> Vec<SourceFile> {
            files
                .iter()
                .filter_map(|file| {
                    Some(SourceFile {
                        path: file.path.strip_prefix(directory)?.to_owned(),
                        bytes: file.bytes.clone(),
                    })
                })
                .collect()
        };
        let library = Library::from_files(&below("modules/")).map_err(|problems| {
            problems
                .into_iter()
                .map(|p| Problem::new(format!("modules/{}", p.place), p.message))
                .collect::<Vec<_>>()
        })?;
        let catalog = Catalog::from_files(&below("catalog/"))?;
        let problems = catalog.problems(&library);
        if !problems.is_empty() {
            return Err(problems);
        }
        let coverage = Coverage::new(&catalog, &library)?;
        let problems = coverage.problems(&catalog);
        if !problems.is_empty() {
            return Err(problems);
        }
        Ok(Self {
            catalog,
            library,
            coverage,
            generator: Generator {
                version: version.to_owned(),
                catalog: fingerprint(files),
            },
        })
    }

    /// The catalog.
    #[must_use]
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// The version of the tool and the hash of its sources.
    #[must_use]
    pub fn generator(&self) -> &Generator {
        &self.generator
    }

    /// The questions, limited to what is tested.
    #[must_use]
    pub fn questions(&self) -> QuestionTree<'_> {
        QuestionTree::new(&self.catalog, &self.coverage)
    }

    /// The modules the answers select, in the order they are composed.
    ///
    /// # Errors
    ///
    /// Fails when two of them refuse each other.
    pub fn select<'a>(
        &'a self,
        answered: &'a [Answered<'_>],
    ) -> Result<Vec<Placed<'a>>, ComposeError> {
        placement::select(&self.library, answered)
    }

    /// Every question that applies with its answer, as texts for the user.
    ///
    /// # Errors
    ///
    /// Fails when the answers do not fit.
    pub fn describe(&self, answers: &Answers) -> Result<Vec<(String, String)>, ComposeError> {
        let messages = &self.catalog.messages;
        let answered = self.questions().resolve(&answers.choices)?;
        let value = |answer: &Answered<'_>| {
            let labels = answer.options.iter().map(|option| {
                let id = format!("option.{}.{}.label", option.question, option.value);
                messages.fill(&id, &[])
            });
            let mut values: Vec<String> = labels.collect();
            if values.is_empty() {
                values = answer.choice.values().to_vec();
            }
            values.join(", ")
        };
        Ok(answered
            .iter()
            .map(|answer| (documents::label(answer, messages), value(answer)))
            .collect())
    }

    /// Builds the whole project in memory.
    ///
    /// # Errors
    ///
    /// Fails when the answers do not fit, or the modules do not fit together.
    pub fn generate(&self, answers: &Answers) -> Result<Tree, ComposeError> {
        let answered = self.questions().resolve(&answers.choices)?;
        let placed = self.select(&answered)?;
        let mut tree = Tree::default();
        let mut shared = Shared::default();
        for placed in &placed {
            Composer {
                module: placed.module.id(),
                identity: identity(answers, placed),
            }
            .place(placed, &mut tree, &mut shared)?;
        }
        for (path, owner, text) in shared.merge()? {
            insert(&mut tree, &path, text_file(text, &owner))?;
        }
        let record = documents::decision_record(
            &answers.project,
            &answered,
            &placed,
            &self.catalog.messages,
        );
        insert(&mut tree, documents::DECISION, text_file(record, ENGINE))?;
        for (path, file) in documents::claude_files(&tree, ENGINE) {
            insert(&mut tree, &path, file)?;
        }
        let stored = answers.to_toml(&self.generator);
        insert(&mut tree, ANSWERS_FILE, text_file(stored, ENGINE))?;
        Ok(tree)
    }
}

/// Places the files of one module with one identity.
struct Composer<'a> {
    module: &'a str,
    identity: Identity,
}

impl Composer<'_> {
    fn place(
        &self,
        placed: &Placed<'_>,
        tree: &mut Tree,
        shared: &mut Shared,
    ) -> Result<(), ComposeError> {
        let manifest = &placed.module.manifest;
        let root = fill_root(
            &manifest.placement.root,
            manifest.module.ecosystem.as_deref(),
            placed.service,
        );
        for (path, content) in &placed.module.files {
            let path = self.path(path)?;
            let full = if root.is_empty() {
                path
            } else {
                format!("{root}/{path}")
            };
            insert(tree, &full, self.file(&full, content)?)?;
        }
        for (path, content) in &placed.module.project_files {
            let path = self.path(path)?;
            insert(tree, &path, self.file(&path, content)?)?;
        }
        for part in &placed.module.shared {
            let file = self.path(&part.file)?;
            let text = self.text(&file, &part.text)?;
            shared.add(
                file,
                Part {
                    module: self.module.to_owned(),
                    format: part.format.clone(),
                    text,
                },
            );
        }
        Ok(())
    }

    fn file(&self, path: &str, content: &Content) -> Result<File, ComposeError> {
        let bytes = match content.text() {
            Some(text) => self.text(path, text)?.into_bytes(),
            None => content.bytes.clone(),
        };
        Ok(File {
            bytes,
            executable: content.executable,
            owner: self.module.to_owned(),
        })
    }

    fn text(&self, path: &str, text: &str) -> Result<String, ComposeError> {
        self.identity
            .text(path, text)
            .map_err(|found| self.leftover(path, &found))
    }

    fn path(&self, path: &str) -> Result<String, ComposeError> {
        self.identity
            .path(path)
            .map_err(|found| self.leftover(path, &found))
    }

    fn leftover(&self, path: &str, found: &[Leftover]) -> ComposeError {
        ComposeError::Leftover {
            module: self.module.to_owned(),
            places: found
                .iter()
                .map(|leftover| format!("{path}:{}: `{}`", leftover.line, leftover.trace))
                .collect(),
        }
    }
}

fn identity(answers: &Answers, placed: &Placed<'_>) -> Identity {
    // Service names were checked when the answers were resolved.
    let service = placed.service.and_then(|name| Slug::new(name).ok());
    Identity::new(&answers.project, service.as_ref())
}

fn insert(tree: &mut Tree, path: &str, file: File) -> Result<(), ComposeError> {
    let path = TreePath::new(path).map_err(|error| ComposeError::Path {
        module: file.owner.clone(),
        error,
    })?;
    Ok(tree.insert(path, file)?)
}

fn text_file(text: String, owner: &str) -> File {
    File {
        bytes: text.into_bytes(),
        executable: false,
        owner: owner.to_owned(),
    }
}

/// A hash over every source file, so that a stored project says exactly what
/// it was generated from.
fn fingerprint(files: &[SourceFile]) -> String {
    let mut files: Vec<&SourceFile> = files.iter().collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let mut hash = Sha256::new();
    for file in files {
        for part in [file.path.as_bytes(), &file.bytes] {
            hash.update((part.len() as u64).to_le_bytes());
            hash.update(part);
        }
    }
    hash.finalize()
        .iter()
        .fold(String::new(), |mut text, byte| {
            use std::fmt::Write as _;
            let _ = write!(text, "{byte:02x}");
            text
        })
}
