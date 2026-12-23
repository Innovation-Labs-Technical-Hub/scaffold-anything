//! Rust: structs, one error enum, a trait, and a macro that expands the
//! contract into one `#[test]` per case.

use std::fmt::Write;

use crate::schema::{EMAIL_RULE, Expect, HEADER, Kind, Schema, TypeDef, Value, quoted, snake};

pub fn render(schema: &Schema) -> Vec<(String, String)> {
    vec![
        ("src/port.rs".to_owned(), port(schema)),
        ("src/contract.rs".to_owned(), contract(schema)),
    ]
}

fn port(s: &Schema) -> String {
    let port_name = &s.port.name;
    let error = format!("{port_name}Error");
    let mut o = format!("//! {HEADER}\n//!\n//! {}\n\nuse std::fmt;\n\n", s.port.doc);
    for t in &s.types {
        let _ = writeln!(
            o,
            "/// {}\n#[derive(Debug, Clone, PartialEq, Eq)]\npub struct {} {{",
            t.doc, t.name
        );
        for f in &t.fields {
            let base = if f.list { "Vec<String>" } else { "String" };
            let ty = if f.optional {
                format!("Option<{base}>")
            } else {
                base.to_owned()
            };
            let _ = writeln!(o, "    /// {}\n    pub {}: {ty},", f.doc, snake(&f.name));
        }
        o.push_str("}\n\n");
    }
    let _ = writeln!(
        o,
        "/// Every error of `{port_name}`.\n#[derive(Debug, Clone, PartialEq, Eq)]\npub enum {error} {{"
    );
    for e in &s.errors {
        let field = if e.has_field {
            "\n        /// The field whose rule was broken.\n        field: String,"
        } else {
            ""
        };
        let _ = writeln!(
            o,
            "    /// {}\n    {} {{{field}\n        /// Explains the error to a person.\n        detail: String,\n    }},",
            e.doc, e.name
        );
    }
    o.push_str("}\n\n");
    let retryable: Vec<String> = s
        .errors
        .iter()
        .filter(|e| e.retryable)
        .map(|e| format!("Self::{} {{ .. }}", e.name))
        .collect();
    let retryable = if retryable.is_empty() {
        "false".to_owned()
    } else {
        format!("matches!(self, {})", retryable.join(" | "))
    };
    let _ = writeln!(
        o,
        "impl {error} {{\n    /// Whether the same call may succeed later.\n    #[must_use]\n    pub fn retryable(&self) -> bool {{\n        {retryable}\n    }}\n}}\n"
    );
    let _ = writeln!(
        o,
        "impl fmt::Display for {error} {{\n    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {{\n        match self {{"
    );
    for e in &s.errors {
        let label = snake(&e.name).replace('_', " ");
        let _ = writeln!(
            o,
            "            Self::{} {{ detail, .. }} => write!(f, \"{label}: {{detail}}\"),",
            e.name
        );
    }
    let _ = writeln!(
        o,
        "        }}\n    }}\n}}\n\nimpl std::error::Error for {error} {{}}\n"
    );
    let _ = writeln!(o, "/// {}\npub trait {port_name} {{", s.port.doc);
    for op in &s.operations {
        let _ = writeln!(
            o,
            "    /// {}\n    ///\n    /// # Errors\n    ///\n    /// Returns a [`{error}`] when the message is refused or cannot be sent.\n    fn {}(&self, message: &{}) -> Result<{}, {error}>;",
            op.doc,
            snake(&op.name),
            op.input,
            op.output
        );
    }
    o.push_str("}\n\n");
    o.push_str(&validator(s.message_type(), &error));
    o
}

fn validator(t: &TypeDef, error: &str) -> String {
    let mut o = format!(
        "/// Checks every rule of the contract on `message`.\n///\n/// # Errors\n///\n/// Returns [`{error}::InvalidMessage`] naming the first broken rule.\npub fn validate_{}(message: &{}) -> Result<(), {error}> {{\n",
        snake(&t.name),
        t.name
    );
    for f in &t.fields {
        let name = snake(&f.name);
        let invalid = |detail: String| {
            format!(
                "return Err({error}::InvalidMessage {{ field: {}.to_owned(), detail: {}.to_owned() }});",
                quoted(&f.name),
                quoted(&detail)
            )
        };
        if let Some(min) = f.min_items {
            let test = if min == 1 {
                format!("message.{name}.is_empty()")
            } else {
                format!("message.{name}.len() < {min}")
            };
            let _ = writeln!(
                o,
                "    if {test} {{\n        {}\n    }}",
                invalid(format!("`{}` needs at least {min} item(s)", f.name))
            );
        }
        if let Some(min) = f.min_length {
            let test = if min == 1 {
                format!("message.{name}.is_empty()")
            } else {
                format!("message.{name}.chars().count() < {min}")
            };
            let _ = writeln!(
                o,
                "    if {test} {{\n        {}\n    }}",
                invalid(format!("`{}` needs at least {min} character(s)", f.name))
            );
        }
        if f.kind == Kind::Email {
            let test = if f.list {
                format!("!message.{name}.iter().all(|a| is_email_address(a))")
            } else {
                format!("!is_email_address(&message.{name})")
            };
            let _ = writeln!(
                o,
                "    if {test} {{\n        {}\n    }}",
                invalid(format!(
                    "`{}` must be an email address: {EMAIL_RULE}",
                    f.name
                ))
            );
        }
    }
    if let Some(one_of) = &t.one_of {
        let absent: Vec<String> = one_of
            .fields
            .iter()
            .map(|f| format!("message.{}.is_none()", snake(f)))
            .collect();
        let _ = writeln!(
            o,
            "    if {} {{\n        return Err({error}::InvalidMessage {{ field: {}.to_owned(), detail: {}.to_owned() }});\n    }}",
            absent.join(" && "),
            quoted(&one_of.report_as),
            quoted(&format!("one of {} is required", one_of.fields.join(", ")))
        );
    }
    o.push_str("    Ok(())\n}\n\nfn is_email_address(value: &str) -> bool {\n    let Some((local, domain)) = value.split_once('@') else {\n        return false;\n    };\n    !local.is_empty()\n        && !domain.contains('@')\n        && domain.contains('.')\n        && !domain.starts_with('.')\n        && !domain.ends_with('.')\n        && !value.chars().any(char::is_whitespace)\n}\n");
    o
}

fn fixture_fn(s: &Schema, name: &str) -> String {
    let t = s.message_type();
    let fixture = s.fixture(name);
    let mut o = format!(
        "/// Contract fixture `{name}`.\n#[must_use]\npub fn {name}() -> {} {{\n    {} {{\n",
        t.name, t.name
    );
    for f in &t.fields {
        let value = match fixture.value(f) {
            Value::Absent => "None".to_owned(),
            Value::Text("") => "String::new()".to_owned(),
            Value::Text(text) => format!("{}.to_owned()", quoted(text)),
            Value::List(items) => {
                let items: Vec<String> = items
                    .iter()
                    .map(|i| format!("{}.to_owned()", quoted(i)))
                    .collect();
                format!("vec![{}]", items.join(", "))
            }
        };
        let value = if f.optional && value != "None" {
            format!("Some({value})")
        } else {
            value
        };
        let _ = writeln!(o, "        {}: {value},", snake(&f.name));
    }
    o.push_str("    }\n}\n");
    o
}

fn contract(s: &Schema) -> String {
    let port_name = &s.port.name;
    let error = format!("{port_name}Error");
    let op = snake(&s.operations[0].name);
    let receipt_id = snake(&s.receipt_type().fields[0].name);
    let macro_name = format!("{}_contract", snake(port_name));
    let mut o = format!(
        "//! {HEADER}\n//!\n//! The contract every `{port_name}` adapter passes.\n\nuse crate::port::{};\n\n",
        s.message_type().name
    );
    for f in &s.fixtures {
        o.push_str(&fixture_fn(s, &f.name));
        o.push('\n');
    }
    let _ = writeln!(
        o,
        "/// Expands to one test per contract case. `$new_sender` is evaluated anew in each test.\n#[macro_export]\nmacro_rules! {macro_name} {{\n    ($new_sender:expr) => {{"
    );
    for case in &s.contract {
        let _ = writeln!(
            o,
            "        #[test]\n        fn {}() {{\n            use $crate::port::{port_name} as _;\n            let sender = $new_sender;",
            case.name
        );
        let send = |fixture: &str| format!("sender.{op}(&$crate::contract::{fixture}())");
        match &case.expect {
            Expect::Outcome(kind) if kind == "receipt" => {
                let _ = writeln!(
                    o,
                    "            let receipt = {}.expect(\"send succeeds\");\n            assert!(!receipt.{receipt_id}.is_empty());",
                    send(&case.sends[0])
                );
            }
            Expect::Outcome(kind) => {
                let assertion = if kind == "same_receipt" {
                    "assert_eq"
                } else {
                    "assert_ne"
                };
                let _ = writeln!(
                    o,
                    "            let first = {}.expect(\"first send succeeds\");\n            let second = {}.expect(\"second send succeeds\");\n            {assertion}!(first.{receipt_id}, second.{receipt_id});",
                    send(&case.sends[0]),
                    send(&case.sends[1])
                );
            }
            Expect::Error { error: kind, field } => {
                let _ = writeln!(
                    o,
                    "            let result = {};\n            assert!(\n                matches!(&result, Err($crate::port::{error}::{kind} {{ field, .. }}) if field == {}),\n                \"want {kind} on {field}, got {{result:?}}\"\n            );",
                    send(&case.sends[0]),
                    quoted(field)
                );
            }
        }
        o.push_str("        }\n");
    }
    o.push_str("    };\n}\n");
    o
}
