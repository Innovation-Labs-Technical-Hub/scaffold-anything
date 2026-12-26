//! The parts of the pages that the catalog says.

use std::fmt::Write as _;

use scaffold_catalog::{Question, QuestionKind};
use scaffold_compose::Engine;

use crate::release::{first_use, page};

/// Every question in the order it is asked, with its options.
pub fn questions(engine: &Engine) -> Result<String, String> {
    let catalog = engine.catalog();
    let said = |id: String| {
        let text = catalog.messages.get(&id);
        text.ok_or_else(|| format!("the catalog has no text `{id}`"))
    };
    let mut page = String::new();
    for question in &catalog.questions {
        let id = &question.id;
        let label = said(format!("question.{id}.label"))?;
        let _ = write!(page, "## {label}\n\nKey: `{}`", key(question));
        page.push_str(match question.kind {
            QuestionKind::One => ", one value.",
            QuestionKind::Several => ", a list of values, which may be empty.",
            QuestionKind::Names => ", a list of names.",
        });
        // Why nobody gets this question today, when that is so.
        let mut held = Vec::new();
        for condition in &question.when {
            let asked = catalog.question(&condition.question);
            let asked = asked.ok_or_else(|| format!("no question `{}`", condition.question))?;
            let verb = match asked.kind {
                QuestionKind::One => "is",
                QuestionKind::Several | QuestionKind::Names => "includes",
            };
            let reasons: Option<Vec<&str>> = condition
                .values
                .iter()
                .map(|value| {
                    let mut options = catalog.options_of(&asked.id);
                    options.find(|o| o.value == *value)?.held_back.as_deref()
                })
                .collect();
            held.extend(reasons.unwrap_or_default());
            let values: Vec<String> = condition.values.iter().map(|v| code(v)).collect();
            let values = values.join(" or ");
            let _ = write!(page, " Asked when `{}` {verb} {values}.", key(asked));
        }
        if !held.is_empty() {
            let _ = write!(page, "\n\n**Not offered yet:** {}", held.join(" "));
        }
        if question.kind == QuestionKind::Names {
            let _ = write!(page, "\n\nDefault: {}.", list(&question.default));
            if question.fixed {
                page.push_str(" Only the default is tested, so it is not asked.");
            }
            page.push_str("\n\n");
            continue;
        }
        page.push_str("\n\n| Value | Name | Default | Needs | Reason |\n");
        page.push_str("| --- | --- | --- | --- | --- |\n");
        // The first one that is offered; the options are in the order of rank.
        let first = catalog.options_of(id).find(|o| o.held_back.is_none());
        for option in catalog.options_of(id) {
            let value = &option.value;
            let name = said(format!("option.{id}.{value}.label"))?;
            let mut reason = said(format!("option.{id}.{value}.reason"))?.to_owned();
            if let Some(held) = &option.held_back {
                let _ = write!(reason, " **Not offered yet:** {held}");
            }
            let default = match question.kind {
                QuestionKind::One => first.is_some_and(|first| first.value == *value),
                _ => question.default.contains(value),
            };
            let default = if default { "yes" } else { "" };
            let needs = list(&option.needs);
            let _ = writeln!(
                page,
                "| `{value}` | {name} | {default} | {needs} | {reason} |"
            );
        }
        page.push('\n');
    }
    Ok(page)
}

/// The key in an answers file, for the services a project has by default.
fn key(question: &Question) -> String {
    // The one service a project has, until a second one is tested.
    question.key(question.each.as_ref().map(|_| "api"))
}

fn code(value: &str) -> String {
    format!("`{value}`")
}

fn list(values: &[String]) -> String {
    let values: Vec<String> = values.iter().map(|v| code(v)).collect();
    values.join(", ")
}

/// The table of the tested combinations.
pub fn combinations(engine: &Engine) -> Result<String, String> {
    let mut table = "| Name | Answers | Tools | Offered |\n| --- | --- | --- | --- |\n".to_owned();
    for row in page::rows(engine)? {
        let tree = engine.sample(&row.choices);
        let tree = tree.map_err(|error| format!("{}: {error}", row.id))?;
        let tools = first_use::tools(&tree)?;
        let page::Row {
            id,
            answers,
            offered,
            ..
        } = row;
        let _ = writeln!(table, "| `{id}` | {answers} | {tools} | {offered} |");
    }
    Ok(table)
}

/// The table of every pinned version with its license.
pub fn versions(engine: &Engine) -> String {
    let mut table =
        "| Name | From | Version | License | Note |\n| --- | --- | --- | --- | --- |\n".to_owned();
    for pin in &engine.catalog().versions.pins {
        let (from, name) = pin.id.split_once(':').unwrap_or(("", &pin.id));
        let mut notes = Vec::new();
        if let (Some(module), Some(reason)) = (&pin.only_for, &pin.reason) {
            notes.push(format!("Only for `{module}`: {reason}"));
        }
        notes.extend(pin.exception.clone());
        let notes = notes.join(" ");
        let (version, license) = (&pin.version, &pin.license);
        let _ = writeln!(
            table,
            "| `{name}` | {from} | `{version}` | {license} | {notes} |"
        );
    }
    table
}

/// The options that are tested and not offered, each with why.
pub fn held_back(engine: &Engine) -> String {
    let catalog = engine.catalog();
    let mut list = String::new();
    for option in &catalog.options {
        let Some(reason) = &option.held_back else {
            continue;
        };
        let (question, value) = (&option.question, &option.value);
        let name = catalog
            .messages
            .get(&format!("option.{question}.{value}.label"));
        let name = name.unwrap_or(value);
        let _ = writeln!(list, "- **{name}** (`{value}`): {reason}");
    }
    if list.is_empty() {
        return "Every option of the catalog is offered.\n".to_owned();
    }
    format!("These are not offered:\n\n{list}")
}
