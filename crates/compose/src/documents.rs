//! Files the engine writes itself, because they depend on the answers or on
//! what the modules brought.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use scaffold_agent_files::{CLAUDE_MD, CLAUDE_MD_CONTENT, CLAUDE_SKILLS_DIR, SKILLS_SOURCE_DIR};
use scaffold_answers::Project;
use scaffold_catalog::Messages;
use scaffold_questions::Answered;
use scaffold_tree::{File, Tree};

use crate::Placed;

/// The record of the answers, below the project.
pub(crate) const DECISION: &str = ".design/decisions/0001-starting-choices.md";

/// Writes down what was chosen, why it was suggested, and what it brought.
pub(crate) fn decision_record(
    project: &Project,
    answered: &[Answered<'_>],
    placed: &[Placed<'_>],
    messages: &Messages,
) -> String {
    let mut text = format!(
        "# 0001. Starting choices\n\n\
         - Status: Accepted\n\n\
         ## Context\n\n\
         {name} was generated from a set of answers. They decide which parts the\n\
         repository started with.\n\n\
         ## Decision\n\n\
         - **Project name:** {name}\n\
         - **Short name** in packages and paths: `{slug}`\n\
         - **Copyright:** {year} {holder}\n",
        name = project.name,
        slug = project.slug,
        year = project.year,
        holder = project.copyright_holder,
    );
    for answer in answered {
        let _ = write!(text, "- **{}:** ", label(answer, messages));
        if answer.options.is_empty() {
            let values = answer.choice.values().join("`, `");
            let values = if values.is_empty() {
                "none".to_owned()
            } else {
                format!("`{values}`")
            };
            let _ = writeln!(text, "{values}");
        } else {
            let options: Vec<String> = answer
                .options
                .iter()
                .map(|option| {
                    let id = format!("option.{}.{}", option.question, option.value);
                    let label = messages.fill(&format!("{id}.label"), &[]);
                    let reason = messages.fill(&format!("{id}.reason"), &[]);
                    format!("{label}. {reason}")
                })
                .collect();
            let _ = writeln!(text, "{}", options.join(" "));
        }
    }
    text.push_str("\n## Consequences\n\nThe repository started with these parts:\n\n");
    let mut seen = BTreeSet::new();
    for placed in placed {
        let identity = &placed.module.manifest.module;
        if seen.insert(&identity.summary) {
            let _ = writeln!(text, "- {}", messages.fill(&identity.summary, &[]));
        }
    }
    text.push_str("\nA later choice gets a record of its own that says which one it replaces.\n");
    text
}

/// What an answer is about, in a few words.
pub(crate) fn label(answer: &Answered<'_>, messages: &Messages) -> String {
    let id = &answer.question.id;
    let label = messages
        .get(&format!("question.{id}.record"))
        .or_else(|| messages.get(&format!("question.{id}.label")))
        .unwrap_or(id)
        .trim_end_matches(['?', ':']);
    match &answer.service {
        Some(service) => format!("{label} ({service})"),
        None => label.to_owned(),
    }
}

/// The files Claude Code reads instead of the shared ones: the import of
/// `AGENTS.md`, and a copy of every skill.
pub(crate) fn claude_files(tree: &Tree, owner: &str) -> Vec<(String, File)> {
    let mut files = vec![(
        CLAUDE_MD.to_owned(),
        File {
            bytes: CLAUDE_MD_CONTENT.as_bytes().to_vec(),
            executable: false,
            owner: owner.to_owned(),
        },
    )];
    files.extend(tree.iter().filter_map(|(path, file)| {
        let below = path
            .as_str()
            .strip_prefix(SKILLS_SOURCE_DIR)?
            .strip_prefix('/')?;
        // Hidden entries are notes of tools, not skills.
        (!below.starts_with('.')).then(|| (format!("{CLAUDE_SKILLS_DIR}/{below}"), file.clone()))
    }));
    files
}
