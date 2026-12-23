//! Puts one module into the project, with the names of the project.

use std::collections::BTreeSet;

use scaffold_answers::{Answers, Slug};
use scaffold_catalog::Catalog;
use scaffold_manifest::{Content, Module};
use scaffold_render::{Identity, Leftover};
use scaffold_tree::{File, Tree, TreePath};

use crate::ComposeError;
use crate::layout::fill_root;
use crate::locks::{self, Found};
use crate::placement::Placed;
use crate::sharing::{Part, Shared};

/// Places the files of one module with one identity.
pub(crate) struct Composer<'a> {
    module: &'a str,
    identity: Identity,
}

impl Composer<'_> {
    pub(crate) fn place(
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

    /// Adds the stored lock file that fits the project, or the module's part
    /// of the README that says how to make one. Says whether it did the latter.
    pub(crate) fn add_lock_file(
        &self,
        catalog: &Catalog,
        module: &Module,
        tree: &mut Tree,
        shared: &mut Shared,
    ) -> Result<bool, ComposeError> {
        let (Some(lock), Some(without)) = (&module.manifest.lock, &module.without_lock) else {
            return Ok(false);
        };
        match locks::find(catalog, &lock.file, tree, |text| {
            self.text(&lock.file, text)
        })? {
            Found::NotNeeded => Ok(false),
            Found::Fits(text) => {
                insert(tree, &lock.file, text_file(text, self.module))?;
                Ok(false)
            }
            Found::Missing => {
                let part = Part {
                    module: self.module.to_owned(),
                    format: without.format.clone(),
                    text: self.text(&without.file, &without.text)?,
                };
                shared.add_behind(without.file.clone(), part);
                Ok(true)
            }
        }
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

/// Prepares placing one module. One that is not placed per service can still
/// name the service, as long as there is a single one it can mean.
pub(crate) fn composer<'a>(
    answers: &Answers,
    placed: &Placed<'a>,
    only_service: Option<&str>,
) -> Composer<'a> {
    let service = placed.service.or(only_service);
    // Service names were checked when the answers were resolved.
    let service = service.and_then(|name| Slug::new(name).ok());
    Composer {
        module: placed.module.id(),
        identity: Identity::new(&answers.project, service.as_ref()),
    }
}

/// The service of a project that has exactly one.
pub(crate) fn only_service<'a>(placed: &[Placed<'a>]) -> Option<&'a str> {
    let services: BTreeSet<&str> = placed.iter().filter_map(|p| p.service).collect();
    let mut services = services.into_iter();
    services.next().filter(|_| services.next().is_none())
}

pub(crate) fn insert(tree: &mut Tree, path: &str, file: File) -> Result<(), ComposeError> {
    let path = TreePath::new(path).map_err(|error| ComposeError::Path {
        module: file.owner.clone(),
        error,
    })?;
    Ok(tree.insert(path, file)?)
}

pub(crate) fn text_file(text: String, owner: &str) -> File {
    File {
        bytes: text.into_bytes(),
        executable: false,
        owner: owner.to_owned(),
    }
}
