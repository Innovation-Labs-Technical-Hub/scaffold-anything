//! Spike: merge files that several modules contribute to, by structure.
//!
//! Rules tried here, for every format:
//! - the first layer gives the starting document, later layers are merged in
//!   the order given;
//! - maps merge key by key, keys keep the order in which they first appeared;
//! - lists are unions that keep first-seen order;
//! - the same scalar set to two different values is a conflict that names
//!   both modules and the path; nothing is written.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// One module's contribution to a shared file.
#[derive(Debug, Clone, Copy)]
pub struct Layer<'a> {
    pub module: &'a str,
    pub text: &'a str,
}

/// Two modules set the same value differently.
#[derive(Debug, PartialEq, Eq)]
pub struct Conflict {
    pub path: String,
    pub first: String,
    pub second: String,
}

impl fmt::Display for Conflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is set differently by modules `{}` and `{}`",
            self.path, self.first, self.second
        )
    }
}

/// Which module set each scalar path first.
type Owners = BTreeMap<String, String>;

fn claim(owners: &mut Owners, path: &str, module: &str, same: bool) -> Result<(), Conflict> {
    let first = owners
        .entry(path.to_owned())
        .or_insert_with(|| module.to_owned())
        .clone();
    if same {
        Ok(())
    } else {
        Err(Conflict {
            path: path.to_owned(),
            first,
            second: module.to_owned(),
        })
    }
}

fn record(owners: &mut Owners, path: &str, module: &str) {
    owners
        .entry(path.to_owned())
        .or_insert_with(|| module.to_owned());
}

// ---------------------------------------------------------------- JSON

/// JSON has no comments; key order is kept.
pub fn merge_json(layers: &[Layer<'_>]) -> Result<String, Conflict> {
    let mut owners = Owners::new();
    let mut result = serde_json::Value::Object(serde_json::Map::new());
    for layer in layers {
        let value: serde_json::Value =
            serde_json::from_str(layer.text).expect("fixture is valid JSON");
        json_into(&mut result, value, "", layer.module, &mut owners)?;
    }
    let mut text = serde_json::to_string_pretty(&result).expect("serializable");
    text.push('\n');
    Ok(text)
}

fn json_into(
    target: &mut serde_json::Value,
    incoming: serde_json::Value,
    path: &str,
    module: &str,
    owners: &mut Owners,
) -> Result<(), Conflict> {
    use serde_json::Value;
    match (target, incoming) {
        (Value::Object(target), Value::Object(incoming)) => {
            for (key, value) in incoming {
                let child = format!("{path}/{key}");
                match target.get_mut(&key) {
                    Some(existing) => json_into(existing, value, &child, module, owners)?,
                    None => {
                        mark_json(&value, &child, module, owners);
                        target.insert(key, value);
                    }
                }
            }
            Ok(())
        }
        (Value::Array(target), Value::Array(incoming)) => {
            for value in incoming {
                if !target.contains(&value) {
                    target.push(value);
                }
            }
            Ok(())
        }
        (target, incoming) => claim(owners, path, module, *target == incoming),
    }
}

fn mark_json(value: &serde_json::Value, path: &str, module: &str, owners: &mut Owners) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map {
                mark_json(child, &format!("{path}/{key}"), module, owners);
            }
        }
        _ => record(owners, path, module),
    }
}

// ---------------------------------------------------------------- TOML

/// TOML keeps comments, blank lines and key order (`toml_edit`).
pub fn merge_toml(layers: &[Layer<'_>]) -> Result<String, Conflict> {
    let mut owners = Owners::new();
    let (first, rest) = layers.split_first().expect("at least one layer");
    let mut result: toml_edit::DocumentMut = first.text.parse().expect("fixture is valid TOML");
    mark_toml(result.as_item(), "", first.module, &mut owners);
    for (index, layer) in rest.iter().enumerate() {
        let incoming: toml_edit::DocumentMut = layer.text.parse().expect("fixture is valid TOML");
        let mut incoming = incoming.as_table().clone();
        // Tables are printed by document position: place each layer's new
        // tables after everything that came before it.
        let offset = 100_000 * (isize::try_from(index).expect("few layers") + 1);
        shift_positions(&mut incoming, offset);
        toml_table_into(
            result.as_table_mut(),
            incoming,
            "",
            layer.module,
            &mut owners,
        )?;
    }
    Ok(result.to_string())
}

fn shift_positions(table: &mut toml_edit::Table, offset: isize) {
    if let Some(position) = table.position() {
        table.set_position(Some(position + offset));
    }
    for (_, item) in table.iter_mut() {
        if let toml_edit::Item::Table(child) = item {
            shift_positions(child, offset);
        }
    }
}

fn toml_table_into(
    target: &mut toml_edit::Table,
    incoming: toml_edit::Table,
    path: &str,
    module: &str,
    owners: &mut Owners,
) -> Result<(), Conflict> {
    use toml_edit::Item;
    for (key, item) in incoming {
        let child = format!("{path}/{key}");
        match target.get_mut(&key) {
            None => {
                mark_toml(&item, &child, module, owners);
                target.insert(&key, item);
            }
            Some(Item::Table(existing)) => match item {
                Item::Table(table) => toml_table_into(existing, table, &child, module, owners)?,
                _ => return claim(owners, &child, module, false),
            },
            Some(Item::Value(existing)) => match (existing, item) {
                (toml_edit::Value::Array(existing), Item::Value(toml_edit::Value::Array(add))) => {
                    let mut appended = false;
                    for value in add {
                        let present = existing
                            .iter()
                            .any(|v| v.to_string().trim() == value.to_string().trim());
                        if !present {
                            existing.push_formatted(value);
                            appended = true;
                        }
                    }
                    if appended {
                        existing.fmt();
                    }
                }
                (existing, Item::Value(value)) => {
                    let same = existing.to_string().trim() == value.to_string().trim();
                    claim(owners, &child, module, same)?;
                }
                _ => return claim(owners, &child, module, false),
            },
            Some(_) => return claim(owners, &child, module, false),
        }
    }
    Ok(())
}

fn mark_toml(item: &toml_edit::Item, path: &str, module: &str, owners: &mut Owners) {
    if let Some(table) = item.as_table_like() {
        for (key, child) in table.iter() {
            mark_toml(child, &format!("{path}/{key}"), module, owners);
        }
    } else {
        record(owners, path, module);
    }
}

// ---------------------------------------------------------------- YAML

/// YAML keeps the comments of the first layer and of inserted blocks
/// (`yaml-edit`, a lossless syntax tree).
pub fn merge_yaml(layers: &[Layer<'_>]) -> Result<String, Conflict> {
    let mut owners = Owners::new();
    let (first, rest) = layers.split_first().expect("at least one layer");
    let result = yaml_edit::Document::from_str(first.text).expect("fixture is valid YAML");
    let root = result.as_mapping().expect("a mapping at the top");
    mark_yaml_mapping(&root, "", first.module, &mut owners);
    for layer in rest {
        let incoming = yaml_edit::Document::from_str(layer.text).expect("fixture is valid YAML");
        let incoming = incoming.as_mapping().expect("a mapping at the top");
        yaml_mapping_into(&root, &incoming, "", layer.module, &mut owners)?;
    }
    Ok(result.to_string())
}

fn yaml_key(node: &yaml_edit::YamlNode) -> String {
    node.as_scalar()
        .map_or_else(|| node.to_string(), yaml_edit::Scalar::unquoted_value)
}

fn yaml_mapping_into(
    target: &yaml_edit::Mapping,
    incoming: &yaml_edit::Mapping,
    path: &str,
    module: &str,
    owners: &mut Owners,
) -> Result<(), Conflict> {
    for (key, value) in incoming.iter() {
        let name = yaml_key(&key);
        let child = format!("{path}/{name}");
        match target.get(name.as_str()) {
            None => {
                mark_yaml(&value, &child, module, owners);
                target.set(name.as_str(), &value);
            }
            Some(existing) => match (existing.as_mapping(), value.as_mapping()) {
                (Some(existing), Some(add)) => {
                    yaml_mapping_into(existing, add, &child, module, owners)?;
                }
                _ => match (existing.as_sequence(), value.as_sequence()) {
                    (Some(existing), Some(add)) => {
                        for item in add.values() {
                            let text = item.to_string();
                            if !existing.values().any(|v| v.to_string() == text) {
                                existing.push(&item);
                            }
                        }
                    }
                    _ => {
                        let same = existing.to_string().trim() == value.to_string().trim();
                        claim(owners, &child, module, same)?;
                    }
                },
            },
        }
    }
    Ok(())
}

fn mark_yaml(node: &yaml_edit::YamlNode, path: &str, module: &str, owners: &mut Owners) {
    match node.as_mapping() {
        Some(mapping) => mark_yaml_mapping(mapping, path, module, owners),
        None => record(owners, path, module),
    }
}

fn mark_yaml_mapping(mapping: &yaml_edit::Mapping, path: &str, module: &str, owners: &mut Owners) {
    for (key, value) in mapping.iter() {
        mark_yaml(
            &value,
            &format!("{path}/{}", yaml_key(&key)),
            module,
            owners,
        );
    }
}

// ---------------------------------------------------------------- Markdown

/// Markdown merges by level-two sections: a section with the same heading
/// gets the later body appended; new sections follow in module order.
pub fn merge_markdown(layers: &[Layer<'_>]) -> String {
    let mut preamble = String::new();
    let mut sections: Vec<(String, String)> = Vec::new();
    for layer in layers {
        let (head, parts) = split_sections(layer.text);
        if preamble.trim().is_empty() {
            preamble = head;
        }
        for (heading, body) in parts {
            match sections.iter_mut().find(|(h, _)| *h == heading) {
                Some((_, existing)) => {
                    let joined = join_markdown(existing, &body);
                    *existing = joined;
                }
                None => sections.push((heading, body.trim().to_owned())),
            }
        }
    }
    let mut out = preamble.trim_end().to_owned();
    for (heading, body) in sections {
        out.push_str(&format!("\n\n{heading}\n\n{body}"));
    }
    out.push('\n');
    out
}

/// Joins two section bodies; two lists that meet become one tight list.
fn join_markdown(existing: &str, added: &str) -> String {
    let (existing, added) = (existing.trim_end(), added.trim());
    let is_item = |line: &str| line.starts_with("- ") || line.starts_with("* ");
    let lists_meet =
        existing.lines().last().is_some_and(is_item) && added.lines().next().is_some_and(is_item);
    let separator = if lists_meet { "\n" } else { "\n\n" };
    format!("{existing}{separator}{added}")
}

fn split_sections(text: &str) -> (String, Vec<(String, String)>) {
    let mut preamble = String::new();
    let mut sections: Vec<(String, String)> = Vec::new();
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
        }
        if !in_code && line.starts_with("## ") {
            sections.push((line.trim_end().to_owned(), String::new()));
            continue;
        }
        let target = match sections.last_mut() {
            Some((_, body)) => body,
            None => &mut preamble,
        };
        target.push_str(line);
        target.push('\n');
    }
    (preamble, sections)
}

// ---------------------------------------------------------------- Line lists

/// Line lists (`.gitignore`, `.dockerignore`): blocks of lines, each block
/// kept with its comment; a pattern appears once, at its first place.
pub fn merge_lines(layers: &[Layer<'_>]) -> String {
    let mut seen = std::collections::BTreeSet::new();
    // A block is its comment lines and its patterns. Blocks with the same
    // comment are one block.
    let mut blocks: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    for layer in layers {
        for block in layer.text.split("\n\n") {
            let lines: Vec<&str> = block
                .lines()
                .map(str::trim_end)
                .filter(|l| !l.is_empty())
                .collect();
            let comment: Vec<String> = lines
                .iter()
                .filter(|l| l.starts_with('#'))
                .map(|l| (*l).to_owned())
                .collect();
            let patterns: Vec<String> = lines
                .iter()
                .filter(|l| !l.starts_with('#'))
                .filter(|l| seen.insert((**l).to_owned()))
                .map(|l| (*l).to_owned())
                .collect();
            if patterns.is_empty() {
                continue;
            }
            match blocks
                .iter_mut()
                .find(|(c, _)| !c.is_empty() && *c == comment)
            {
                Some((_, existing)) => existing.extend(patterns),
                None => blocks.push((comment, patterns)),
            }
        }
    }
    let blocks: Vec<Vec<String>> = blocks
        .into_iter()
        .map(|(mut comment, patterns)| {
            comment.extend(patterns);
            comment
        })
        .collect();
    let mut out = blocks
        .iter()
        .map(|block| block.join("\n"))
        .collect::<Vec<_>>()
        .join("\n\n");
    out.push('\n');
    out
}
