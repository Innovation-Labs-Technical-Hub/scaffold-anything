use scaffold_answers::{Answers, Generator, Project, Slug};
use scaffold_catalog::Catalog;
use scaffold_manifest::{Library, Problem, SourceFile};
use scaffold_questions::{
    Answered, Choices, Coverage, FlowError, QuestionTree, combination_choices,
};
use scaffold_tree::Tree;
use sha2::{Digest, Sha256};

use crate::composer::{composer, insert, only_service, text_file};
use crate::placement::{self, Placed};
use crate::sharing::Shared;
use crate::{ComposeError, documents, locks};

/// Where the answers are stored in a project.
const ANSWERS_FILE: &str = ".scaffold/answers.toml";
/// The owner of files no module wrote.
const ENGINE: &str = "scaffold";
const README: &str = "README.md";
/// The project and the service the module sources are written for.
const SAMPLE: &str = "scaffold-sample";
const SAMPLE_SERVICE: &str = "sample-service";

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

    /// Offers options held back, too. Only the checks that prove them do so.
    #[must_use]
    pub fn with_held_back(mut self) -> Self {
        self.coverage = self.coverage.with_held_back();
        self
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

    /// The tested combinations with their answers.
    ///
    /// # Errors
    ///
    /// Fails when the answers of one cannot be read, which loading refuses.
    pub fn combinations(&self) -> Result<Vec<(String, Choices)>, String> {
        let combinations = self.catalog.combinations.iter();
        combinations
            .map(|one| Ok((one.id.clone(), combination_choices(&one.answers)?)))
            .collect()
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

    /// The lock files a generated project has to start without, because the
    /// answers are no tested combination of their own. `has` says whether the
    /// project has a file.
    pub fn missing_lock_files(&self, has: impl Fn(&str) -> bool) -> Vec<String> {
        locks::missing(&self.library, has)
    }

    /// Every tested combination without a lock file that fits it.
    ///
    /// # Errors
    ///
    /// Fails when a combination cannot be composed.
    pub fn lock_problems(&self) -> Result<Vec<Problem>, String> {
        let mut problems = Vec::new();
        for (id, choices) in self.combinations()? {
            let sample = self.sample(&choices).map_err(|e| format!("{id}: {e}"))?;
            if !self.missing_lock_files(|name| sample.has(name)).is_empty() {
                problems.push(locks::why_missing(&self.catalog, &id, &sample));
            }
        }
        Ok(problems)
    }

    /// Builds the whole project in memory.
    ///
    /// # Errors
    ///
    /// Fails when the answers do not fit, or the modules do not fit together.
    pub fn generate(&self, answers: &Answers) -> Result<Tree, ComposeError> {
        self.build(answers, false)
    }

    /// Builds the project the module sources are written as: the sample
    /// identity stays, also for a single service. What is developed in it can go
    /// back into the modules as it is.
    ///
    /// # Errors
    ///
    /// Fails when the answers do not fit, or the modules do not fit together.
    pub fn sample(&self, choices: &Choices) -> Result<Tree, ComposeError> {
        let slug = Slug::new(SAMPLE).map_err(|problem| FlowError::Name {
            key: "project.slug".to_owned(),
            value: SAMPLE.to_owned(),
            problem,
        })?;
        let answers = Answers {
            project: Project {
                name: "Scaffold Sample".to_owned(),
                slug,
                copyright_holder: "Scaffold Sample Authors".to_owned(),
                year: 2001,
            },
            choices: choices.clone(),
        };
        self.build(&answers, true)
    }

    fn build(&self, answers: &Answers, is_sample: bool) -> Result<Tree, ComposeError> {
        let answered = self.questions().resolve(&answers.choices)?;
        let mut placed = self.select(&answered)?;
        if is_sample && only_service(&placed).is_some() {
            for placed in &mut placed {
                placed.service = placed.service.map(|_| SAMPLE_SERVICE);
            }
        }
        let only_service = only_service(&placed);
        let mut tree = Tree::default();
        let mut shared = Shared::default();
        for placed in &placed {
            composer(answers, placed, only_service).place(placed, &mut tree, &mut shared)?;
        }
        for (path, owner, text) in shared.merge()? {
            insert(&mut tree, &path, text_file(text, &owner))?;
        }
        for placed in &placed {
            let composer = composer(answers, placed, only_service);
            if composer.add_lock_file(&self.catalog, placed.module, &mut tree, &mut shared)? {
                let text = shared.merge_one(README)?;
                tree.replace(README, text.into_bytes());
            }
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
