//! The templates of the tool and those made for tests, checked and composed.

use std::path::Path;

use scaffold_answers::{Answers, Project, Slug};
use scaffold_compose::Engine;
use scaffold_questions::Choices;
use scaffold_tree::Tree;

use crate::documents;

/// The name of the templates a user gets.
pub const REAL: &str = "templates";
/// The name of those made for tests.
pub const FIXTURES: &str = "fixtures";

/// A place with `catalog/` and `modules/`.
pub struct Templates {
    /// Where it is, relative to the repository.
    pub name: &'static str,
    pub engine: Engine,
}

/// Loads both, which checks every rule of the modules and the catalog.
pub fn load(root: &Path) -> Result<Vec<Templates>, String> {
    [(REAL, ""), (FIXTURES, "fixtures")]
        .into_iter()
        .map(|(name, directory)| {
            let sources = scaffold_sources::read(&root.join(directory))
                .map_err(|error| format!("{name}: {error}"))?;
            // Output that is compared must not change with a release.
            let engine = Engine::load(&sources, "0.0.0").map_err(|problems| {
                let problems: Vec<String> =
                    problems.iter().map(|p| format!("{name}: {p}")).collect();
                problems.join("\n")
            })?;
            Ok(Templates {
                name,
                engine: engine.with_held_back(),
            })
        })
        .collect()
}

/// Fixed answers for everything that is not a choice.
pub fn answers(choices: Choices) -> Result<Answers, String> {
    Ok(Answers {
        project: Project {
            name: "Order Desk".to_owned(),
            slug: Slug::new("order-desk").map_err(|error| error.to_string())?,
            copyright_holder: "Acme".to_owned(),
            year: 2026,
        },
        choices,
    })
}

/// The tested combinations with their choices.
pub fn combinations(templates: &Templates) -> Result<Vec<(String, Answers)>, String> {
    let combinations = templates.engine.combinations()?;
    combinations
        .into_iter()
        .map(|(id, choices)| Ok((id, answers(choices)?)))
        .collect()
}

pub fn catalog(root: &Path) -> Result<(), String> {
    for templates in load(root)? {
        let catalog = templates.engine.catalog();
        println!(
            "{}: {} options, {} versions, {} tested combinations",
            templates.name,
            catalog.options.len(),
            catalog.versions.pins.len(),
            catalog.combinations.len()
        );
        let problems = templates.engine.lock_problems()?;
        if !problems.is_empty() {
            let problems: Vec<String> = problems
                .iter()
                .map(|problem| format!("{}: {problem}", templates.name))
                .collect();
            return Err(format!(
                "{}\nRun `cargo xtask locks update` to make the lock files anew.",
                problems.join("\n")
            ));
        }
    }
    Ok(())
}

pub fn matrix(root: &Path) -> Result<(), String> {
    let mut problems = Vec::new();
    for templates in load(root)? {
        let every = templates.engine.questions().every_combination();
        let every = every.map_err(|error| error.to_string())?;
        println!("{}: {} possible combinations", templates.name, every.len());
        for choices in every {
            let shown = shown(&choices);
            problems.extend(
                compose(&templates.engine, choices)
                    .into_iter()
                    .map(|problem| format!("{} with {shown}: {problem}", templates.name)),
            );
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

/// Composes one combination in memory and returns what is wrong with it.
fn compose(engine: &Engine, choices: Choices) -> Vec<String> {
    let tree: Result<Tree, String> = answers(choices)
        .and_then(|answers| engine.generate(&answers).map_err(|error| error.to_string()));
    match tree {
        Ok(tree) => documents::problems(&tree),
        Err(error) => vec![error],
    }
}

fn shown(choices: &Choices) -> String {
    let parts: Vec<String> = choices
        .iter()
        .map(|(key, choice)| format!("{key}={}", choice.values().join("+")))
        .collect();
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
    }

    /// Scenario: catalog: Every combination composes
    #[test]
    fn every_combination_is_composed_and_failures_are_named() {
        assert_eq!(matrix(root()), Ok(()));

        // Two modules that both write a file, which only some choices show.
        let mut sources = scaffold_sources::read(&root().join("fixtures")).expect("readable");
        for module in ["infra/cache", "feature/queue"] {
            sources.push(scaffold_manifest::SourceFile {
                path: format!("modules/{module}/project/clash.md"),
                bytes: b"Clash\n".to_vec(),
            });
        }
        let engine = Engine::load(&sources, "0.0.0").expect("valid on their own");
        let every = engine.questions().every_combination().expect("answers fit");
        let count = every.len();
        let failed: Vec<String> = every
            .into_iter()
            .filter(|choices| !compose(&engine, choices.clone()).is_empty())
            .map(|choices| shown(&choices))
            .collect();
        assert!(!failed.is_empty() && failed.len() < count);
        for failed in failed {
            assert!(failed.contains("backend.jobs=queue"), "{failed}");
            assert!(failed.contains("cache"), "{failed}");
        }
    }
}
