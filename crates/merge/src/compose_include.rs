//! The root Compose file holds a project name and a list of files to include.
//! Every module keeps its services in a file of its own, so no YAML has to be
//! merged. Only that shape is read; anything else is refused.

use crate::{Fragment, MergeError, invalid};

#[derive(Default)]
struct Root {
    /// Lines before the list: comments, blank lines and the name.
    head: Vec<String>,
    includes: Vec<String>,
}

pub(crate) fn merge(fragments: &[Fragment<'_>]) -> Result<String, MergeError> {
    let mut result = Root::default();
    for (index, fragment) in fragments.iter().enumerate() {
        let root = parse(fragment.text).map_err(|reason| invalid(fragment.module, reason))?;
        if index == 0 {
            result.head = root.head;
        } else if root.head.iter().any(|line| line.starts_with("name:")) {
            return Err(invalid(fragment.module, "only the first file sets `name`"));
        }
        for include in root.includes {
            if !result.includes.contains(&include) {
                result.includes.push(include);
            }
        }
    }
    let mut lines = result.head;
    if result.includes.is_empty() {
        lines.push("include: []".to_owned());
    } else {
        lines.push("include:".to_owned());
        lines.extend(result.includes.iter().map(|path| format!("  - {path}")));
    }
    Ok(lines.join("\n") + "\n")
}

fn parse(text: &str) -> Result<Root, String> {
    let mut root = Root::default();
    let mut in_list = false;
    for (index, line) in text.lines().enumerate() {
        let line = line.trim_end();
        let refused = || {
            format!(
                "line {}: `{line}` is not part of a name and an include list; \
                 put services in a file of their own",
                index + 1
            )
        };
        if in_list {
            match line.strip_prefix("  - ") {
                Some(path) => root.includes.push(path.to_owned()),
                None if line.is_empty() => {}
                None => return Err(refused()),
            }
        } else if line == "include:" || line == "include: []" {
            in_list = true;
        } else if line.is_empty() || line.starts_with('#') || line.starts_with("name: ") {
            root.head.push(line.to_owned());
        } else {
            return Err(refused());
        }
    }
    if in_list {
        Ok(root)
    } else {
        Err("it has no `include:` list".to_owned())
    }
}
