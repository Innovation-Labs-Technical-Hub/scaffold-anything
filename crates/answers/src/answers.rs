use std::collections::BTreeMap;

use toml::{Table, Value};

use crate::{Choice, Given, SCHEMA, Slug};

const HEADER: &str = "\
# The answers this project was generated from. scaffold reads them to add to
# or update the project; the project itself does not need them.

";

/// Identity of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// The name as people write it.
    pub name: String,
    /// The short name for packages and paths.
    pub slug: Slug,
    /// Who holds the copyright.
    pub copyright_holder: String,
    /// The year in the copyright line, fixed when the project was created.
    pub year: i64,
}

/// What generated a project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Generator {
    /// The version of the tool.
    pub version: String,
    /// The hash of its catalog and modules.
    pub catalog: String,
}

/// Complete answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answers {
    /// Identity of the project.
    pub project: Project,
    /// The answer to every question that applies, by key.
    pub choices: BTreeMap<String, Choice>,
}

impl Answers {
    /// The stored form, which [`Given::parse`] reads back.
    #[must_use]
    pub fn to_toml(&self, generator: &Generator) -> String {
        let mut table = Table::new();
        table.insert("schema".to_owned(), Value::Integer(SCHEMA));
        let project = &self.project;
        for (key, value) in [
            ("project.name", project.name.as_str()),
            ("project.slug", project.slug.as_str()),
            ("project.copyright_holder", &project.copyright_holder),
            ("generator.version", &generator.version),
            ("generator.catalog", &generator.catalog),
        ] {
            put(&mut table, key, Value::String(value.to_owned()));
        }
        put(&mut table, "project.year", Value::Integer(project.year));
        for (key, choice) in &self.choices {
            let value = match choice {
                Choice::One(value) => Value::String(value.clone()),
                Choice::Many(values) => {
                    Value::Array(values.iter().cloned().map(Value::String).collect())
                }
            };
            put(&mut table, key, value);
        }
        format!("{HEADER}{table}")
    }

    /// The same answers in the form a person would have given them.
    #[must_use]
    pub fn as_given(&self) -> Given {
        Given {
            name: Some(self.project.name.clone()),
            slug: Some(self.project.slug.clone()),
            copyright_holder: Some(self.project.copyright_holder.clone()),
            year: Some(self.project.year),
            choices: self.choices.clone(),
            generator: None,
        }
    }
}

/// Sets a dotted key, creating the tables above it. The keys come from one
/// list of questions, where no key is also the group of another.
fn put(table: &mut Table, key: &str, value: Value) {
    match key.split_once('.') {
        None => {
            table.insert(key.to_owned(), value);
        }
        Some((group, rest)) => {
            let entry = table
                .entry(group)
                .or_insert_with(|| Value::Table(Table::new()));
            if let Value::Table(inner) = entry {
                put(inner, rest, value);
            }
        }
    }
}
