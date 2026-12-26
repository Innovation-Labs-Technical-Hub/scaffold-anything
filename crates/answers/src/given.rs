use std::collections::BTreeMap;
use std::fmt;

use toml::{Table, Value};

use crate::{Answers, Choice, Generator, NameError, Project, Slug, check_line};

/// The number of the answers format this version reads and writes.
pub const SCHEMA: i64 = 1;

/// Answers as given: what is missing takes its default later.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Given {
    /// The project name, as people write it.
    pub name: Option<String>,
    /// The short name for packages and paths.
    pub slug: Option<Slug>,
    /// Who holds the copyright.
    pub copyright_holder: Option<String>,
    /// The year in the copyright line.
    pub year: Option<i64>,
    /// Answers to the questions of the catalog, by key.
    pub choices: BTreeMap<String, Choice>,
    /// What generated the project, in a stored answers file.
    pub generator: Option<Generator>,
}

/// Why an answers file cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GivenError {
    /// The file is not TOML.
    Syntax(String),
    /// The file has no format number.
    SchemaMissing,
    /// The format is not the one this version reads.
    SchemaUnknown(String),
    /// A key has a value of the wrong type.
    Type {
        /// The key.
        key: String,
        /// What it should be.
        expected: &'static str,
    },
    /// A name cannot be used.
    Name {
        /// The key.
        key: String,
        /// Why.
        problem: NameError,
    },
    /// `[generator]` has a key that is not known.
    UnknownKey(String),
}

impl fmt::Display for GivenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(reason) => write!(f, "it is not valid TOML: {reason}"),
            Self::SchemaMissing => write!(f, "`schema` is missing; add `schema = {SCHEMA}`"),
            Self::SchemaUnknown(found) => write!(
                f,
                "`schema` is {found}, and this version of scaffold reads {SCHEMA}"
            ),
            Self::Type { key, expected } => write!(f, "`{key}` must be {expected}"),
            Self::Name { key, problem } => write!(f, "`{key}` cannot be used: {problem}"),
            Self::UnknownKey(key) => write!(f, "`{key}` is not a known key"),
        }
    }
}

impl std::error::Error for GivenError {}

const TEXT: &str = "a text";

impl Given {
    /// Reads an answers file.
    ///
    /// Keys that belong to no question are kept in `choices`; whoever knows
    /// the questions refuses them.
    ///
    /// # Errors
    ///
    /// Fails when the file is not TOML, has another format number, or holds a
    /// value of the wrong type or a name that cannot be written safely.
    pub fn parse(text: &str) -> Result<Self, GivenError> {
        let mut table: Table = text
            .parse()
            .map_err(|e: toml::de::Error| GivenError::Syntax(e.to_string().trim().to_owned()))?;
        match table.remove("schema") {
            None => return Err(GivenError::SchemaMissing),
            Some(Value::Integer(SCHEMA)) => {}
            Some(other) => return Err(GivenError::SchemaUnknown(other.to_string())),
        }
        let mut given = Self::default();
        if let Some(generator) = table.remove("generator") {
            given.generator = Some(read_generator(generator)?);
        }
        if let Some(project) = table.get_mut("project") {
            let project = project.as_table_mut().ok_or(GivenError::Type {
                key: "project".to_owned(),
                expected: "a table",
            })?;
            given.read_project(project)?;
        }
        flatten("", table, &mut given.choices)?;
        Ok(given)
    }

    /// The text the tool stores for these answers, whatever the form of the file
    /// they were read from. `None` when something is missing that it stores.
    #[must_use]
    pub fn to_stored(&self) -> Option<String> {
        let answers = Answers {
            project: Project {
                name: self.name.clone()?,
                slug: self.slug.clone()?,
                copyright_holder: self.copyright_holder.clone()?,
                year: self.year?,
            },
            choices: self.choices.clone(),
        };
        Some(answers.to_toml(self.generator.as_ref()?))
    }

    fn read_project(&mut self, project: &mut Table) -> Result<(), GivenError> {
        for (name, target) in [
            ("name", &mut self.name),
            ("copyright_holder", &mut self.copyright_holder),
        ] {
            if let Some(value) = project.remove(name) {
                let key = format!("project.{name}");
                let text = text(value, &key)?;
                check_line(&text).map_err(|problem| GivenError::Name { key, problem })?;
                *target = Some(text.trim().to_owned());
            }
        }
        if let Some(value) = project.remove("slug") {
            let key = "project.slug".to_owned();
            let slug = Slug::new(&text(value, &key)?);
            self.slug = Some(slug.map_err(|problem| GivenError::Name { key, problem })?);
        }
        if let Some(value) = project.remove("year") {
            let year = value
                .as_integer()
                .filter(|year| (1900..=9999).contains(year));
            self.year = Some(year.ok_or(GivenError::Type {
                key: "project.year".to_owned(),
                expected: "a year from 1900 to 9999",
            })?);
        }
        Ok(())
    }
}

fn text(value: Value, key: &str) -> Result<String, GivenError> {
    match value {
        Value::String(text) => Ok(text),
        _ => Err(GivenError::Type {
            key: key.to_owned(),
            expected: TEXT,
        }),
    }
}

fn read_generator(value: Value) -> Result<Generator, GivenError> {
    let Value::Table(mut table) = value else {
        return Err(GivenError::Type {
            key: "generator".to_owned(),
            expected: "a table",
        });
    };
    let mut take = |name: &str| {
        let key = format!("generator.{name}");
        text(
            table.remove(name).unwrap_or(Value::String(String::new())),
            &key,
        )
    };
    let generator = Generator {
        version: take("version")?,
        catalog: take("catalog")?,
    };
    match table.keys().next() {
        Some(key) => Err(GivenError::UnknownKey(format!("generator.{key}"))),
        None => Ok(generator),
    }
}

fn flatten(
    parent: &str,
    table: Table,
    choices: &mut BTreeMap<String, Choice>,
) -> Result<(), GivenError> {
    for (name, value) in table {
        let key = if parent.is_empty() {
            name
        } else {
            format!("{parent}.{name}")
        };
        let choice = match value {
            Value::Table(table) => {
                flatten(&key, table, choices)?;
                continue;
            }
            Value::String(text) => Choice::One(text),
            Value::Array(values) => Choice::Many(
                values
                    .into_iter()
                    .map(|value| text(value, &key))
                    .collect::<Result<_, _>>()?,
            ),
            _ => {
                return Err(GivenError::Type {
                    key,
                    expected: "a text or a list of texts",
                });
            }
        };
        choices.insert(key, choice);
    }
    Ok(())
}
