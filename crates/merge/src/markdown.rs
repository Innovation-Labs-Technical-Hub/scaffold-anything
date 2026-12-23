//! Markdown merges by level-two sections: a section with the same heading
//! gets the later text appended, new sections follow in module order.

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
        blocks.push(section.heading);
        blocks.push(section.body.trim().to_owned());
    }
    blocks.retain(|block| !block.is_empty());
    Ok(blocks.join("\n\n") + "\n")
}

/// Joins two section bodies; two lists that meet become one tight list.
fn join(existing: &str, added: &str) -> String {
    let (existing, added) = (existing.trim_end(), added.trim());
    let is_item = |line: &str| line.starts_with("- ") || line.starts_with("| ");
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
