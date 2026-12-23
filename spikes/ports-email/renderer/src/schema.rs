//! The neutral port schema and the naming helpers every emitter shares.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Schema {
    pub port: Port,
    pub types: Vec<TypeDef>,
    pub errors: Vec<ErrorDef>,
    pub operations: Vec<Operation>,
    pub fixtures: Vec<Fixture>,
    pub contract: Vec<Case>,
    pub targets: Targets,
}

#[derive(Debug, Deserialize)]
pub struct Port {
    pub name: String,
    pub doc: String,
}

#[derive(Debug, Deserialize)]
pub struct TypeDef {
    pub name: String,
    pub doc: String,
    pub fields: Vec<Field>,
    #[serde(default)]
    pub one_of: Option<OneOf>,
}

#[derive(Debug, Deserialize)]
pub struct Field {
    pub name: String,
    pub kind: Kind,
    #[serde(default)]
    pub list: bool,
    #[serde(default)]
    pub optional: bool,
    pub min_items: Option<usize>,
    pub min_length: Option<usize>,
    pub doc: String,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    String,
    Email,
}

#[derive(Debug, Deserialize)]
pub struct OneOf {
    pub fields: Vec<String>,
    pub report_as: String,
}

#[derive(Debug, Deserialize)]
pub struct ErrorDef {
    pub name: String,
    pub doc: String,
    #[serde(default)]
    pub has_field: bool,
    pub retryable: bool,
}

#[derive(Debug, Deserialize)]
pub struct Operation {
    pub name: String,
    pub doc: String,
    pub input: String,
    pub output: String,
}

#[derive(Debug, Deserialize)]
pub struct Fixture {
    pub name: String,
    pub values: toml::Table,
}

#[derive(Debug, Deserialize)]
pub struct Case {
    pub name: String,
    pub sends: Vec<String>,
    pub expect: Expect,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Expect {
    Outcome(String),
    Error { error: String, field: String },
}

#[derive(Debug, Deserialize)]
pub struct Targets {
    pub go_module: String,
    pub java_package: String,
}

/// A value a fixture gives a field.
pub enum Value<'a> {
    Absent,
    Text(&'a str),
    List(Vec<&'a str>),
}

impl Schema {
    pub fn type_def(&self, name: &str) -> &TypeDef {
        self.types
            .iter()
            .find(|t| t.name == name)
            .unwrap_or_else(|| panic!("unknown type {name}"))
    }

    pub fn fixture(&self, name: &str) -> &Fixture {
        self.fixtures
            .iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("unknown fixture {name}"))
    }

    /// The input type of the first operation: the one fixtures describe.
    pub fn message_type(&self) -> &TypeDef {
        self.type_def(&self.operations[0].input)
    }

    /// The output type of the first operation.
    pub fn receipt_type(&self) -> &TypeDef {
        self.type_def(&self.operations[0].output)
    }
}

impl Fixture {
    pub fn value(&self, field: &Field) -> Value<'_> {
        match self.values.get(&field.name) {
            None => Value::Absent,
            Some(toml::Value::String(text)) => Value::Text(text),
            Some(toml::Value::Array(items)) => Value::List(
                items
                    .iter()
                    .map(|v| v.as_str().expect("list of strings"))
                    .collect(),
            ),
            Some(other) => panic!("unsupported fixture value {other}"),
        }
    }
}

pub fn words(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for c in name.chars() {
        if c == '_' || c == '-' {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
        } else if c.is_ascii_uppercase() && !current.is_empty() {
            out.push(std::mem::take(&mut current));
            current.push(c.to_ascii_lowercase());
        } else {
            current.push(c.to_ascii_lowercase());
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_ascii_uppercase().to_string() + chars.as_str()
    })
}

pub fn camel(name: &str) -> String {
    let words = words(name);
    let mut out = words[0].clone();
    for word in &words[1..] {
        out.push_str(&capitalized(word));
    }
    out
}

pub fn snake(name: &str) -> String {
    words(name).join("_")
}

pub fn kebab(name: &str) -> String {
    words(name).join("-")
}

/// Go initialisms keep their case, as `golint` and `staticcheck` expect.
pub fn go_exported(name: &str) -> String {
    words(name)
        .iter()
        .map(|w| match w.as_str() {
            "id" | "html" | "url" | "http" | "api" => w.to_ascii_uppercase(),
            _ => capitalized(w),
        })
        .collect()
}

/// A string literal that is valid in every target language.
pub fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Every language implements the same address rule, stated once here:
/// exactly one `@`, something before it, a domain with a dot that neither
/// starts nor ends it, and no whitespace.
pub const EMAIL_RULE: &str = "one `@`, a local part, a dotted domain, no whitespace";

pub const HEADER: &str =
    "Generated from schema/email-sender.toml by the port renderer. Do not edit.";
