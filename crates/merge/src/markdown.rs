//! Markdown merges by level-two sections: a section with the same heading
//! gets the later text appended, new sections follow in module order. A
//! heading without text only gives a later section its place.

use crate::{Fragment, MergeError, invalid};

struct Section {
    heading: String,
    body: String,
}

pub(crate) fn merge(fragments: &[Fragment<'_>]) -> Result<String, MergeError> {
    let mut introduction = String::new();
    let mut sections: Vec<Section> = Vec::new();
    for (index, fragment) in fragments.iter().enumerate() {
        let (head, parts) = split(fragment.text);
        if index == 0 {
            introduction = head;
        } else if !head.trim().is_empty() {
            return Err(invalid(
                fragment.module,
                "it has text before its first `## ` heading, which has no place in the merged file",
            ));
        }
        for part in parts {
            match sections.iter_mut().find(|s| s.heading == part.heading) {
                Some(existing) => existing.body = join(&existing.body, &part.body),
                None => sections.push(part),
            }
        }
    }
    let mut blocks = vec![introduction.trim_end().to_owned()];
    for section in sections {
        if section.body.trim().is_empty() {
            continue;
        }
        blocks.push(section.heading);
        blocks.push(section.body.trim().to_owned());
    }
    blocks.retain(|block| !block.is_empty());
    Ok(blocks.join("\n\n") + "\n")
}

/// Joins two section bodies. Two lists that meet become one tight list, and
/// two tables with the same columns one table.
fn join(existing: &str, added: &str) -> String {
    let (existing, added) = (existing.trim(), added.trim());
    if let (Some(columns), Some((same, rows))) = (columns_at_the_end(existing), table(added))
        && columns == same
    {
        return format!("{existing}\n{rows}");
    }
    let is_item = |line: &str| line.starts_with("- ");
    // A wrapped list item ends in an indented line.
    let ends_in_list = existing
        .lines()
        .rev()
        .find(|line| !line.starts_with("  "))
        .is_some_and(is_item);
    let lists_meet = ends_in_list && added.lines().next().is_some_and(is_item);
    let separator = if lists_meet { "\n" } else { "\n\n" };
    format!("{existing}{separator}{added}")
}

/// The line with the columns of the table a text ends with.
fn columns_at_the_end(text: &str) -> Option<&str> {
    let start = text.rfind("\n\n").map_or(0, |end| end + 2);
    table(&text[start..]).map(|(columns, _)| columns)
}

/// The line with the columns of the table a text begins with, and what
/// follows the line below it.
fn table(text: &str) -> Option<(&str, &str)> {
    let (columns, rest) = text.split_once('\n')?;
    let (rule, rows) = rest.split_once('\n')?;
    let is_rule = rule.starts_with('|') && rule.chars().all(|c| "|-: ".contains(c));
    (columns.starts_with('|') && is_rule).then_some((columns, rows))
}

fn split(text: &str) -> (String, Vec<Section>) {
    let mut introduction = String::new();
    let mut sections: Vec<Section> = Vec::new();
    let mut fence: Option<&str> = None;
    for line in text.lines() {
        let start = line.trim_start();
        match fence {
            Some(mark) if start.starts_with(mark) => fence = None,
            Some(_) => {}
            None => fence = ["```", "~~~"].into_iter().find(|m| start.starts_with(m)),
        }
        if fence.is_none() && line.starts_with("## ") {
            sections.push(Section {
                heading: line.trim_end().to_owned(),
                body: String::new(),
            });
            continue;
        }
        let target = sections
            .last_mut()
            .map_or(&mut introduction, |section| &mut section.body);
        target.push_str(line);
        target.push('\n');
    }
    (introduction, sections)
}
