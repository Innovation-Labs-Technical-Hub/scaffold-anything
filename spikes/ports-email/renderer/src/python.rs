//! Python: frozen dataclasses, an exception hierarchy, a `Protocol`, and a
//! contract mixin for `unittest`.

use std::fmt::Write;

use crate::schema::{EMAIL_RULE, Expect, HEADER, Kind, Schema, TypeDef, Value, quoted, snake};

const KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda",
    "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

/// A field name that is valid Python: keywords get a trailing underscore (PEP 8).
fn ident(name: &str) -> String {
    let name = snake(name);
    if KEYWORDS.contains(&name.as_str()) {
        format!("{name}_")
    } else {
        name
    }
}

pub fn render(schema: &Schema) -> Vec<(String, String)> {
    let package = format!("{}_port", crate::schema::words(&schema.port.name)[0]);
    vec![
        (format!("{package}/__init__.py"), port(schema)),
        (format!("{package}/contract.py"), contract(schema, &package)),
        (format!("{package}/py.typed"), String::new()),
    ]
}

fn port(s: &Schema) -> String {
    let port_name = &s.port.name;
    let mut o = format!(
        "# {HEADER}\n\"\"\"{}\"\"\"\n\nfrom __future__ import annotations\n\nfrom dataclasses import dataclass\nfrom typing import Protocol\n\n",
        s.port.doc
    );
    for t in &s.types {
        let _ = writeln!(
            o,
            "\n@dataclass(frozen=True, kw_only=True)\nclass {}:\n    \"\"\"{}\"\"\"\n",
            t.name, t.doc
        );
        for f in &t.fields {
            let base = if f.list { "tuple[str, ...]" } else { "str" };
            let line = if f.optional {
                format!("{}: {base} | None = None", ident(&f.name))
            } else {
                format!("{}: {base}", ident(&f.name))
            };
            let _ = writeln!(o, "    {line}\n    \"\"\"{}\"\"\"", f.doc);
        }
        o.push('\n');
    }
    let _ = writeln!(
        o,
        "\nclass {port_name}Error(Exception):\n    \"\"\"Base of every error of {port_name}.\"\"\"\n\n    retryable: bool = False\n\n    def __init__(self, detail: str) -> None:\n        super().__init__(detail)\n        self.detail = detail\n"
    );
    for e in &s.errors {
        let _ = writeln!(
            o,
            "\nclass {}Error({port_name}Error):\n    \"\"\"{}\"\"\"\n\n    retryable = {}",
            e.name,
            e.doc,
            if e.retryable { "True" } else { "False" }
        );
        if e.has_field {
            o.push_str("\n    def __init__(self, field: str, detail: str) -> None:\n        super().__init__(detail)\n        self.field = field\n");
        }
        o.push('\n');
    }
    let _ = writeln!(
        o,
        "\nclass {port_name}(Protocol):\n    \"\"\"{}\"\"\"\n",
        s.port.doc
    );
    for op in &s.operations {
        let _ = writeln!(
            o,
            "    def {}(self, message: {}) -> {}:\n        \"\"\"{}\"\"\"\n        ...\n",
            snake(&op.name),
            op.input,
            op.output,
            op.doc
        );
    }
    o.push_str(&validator(s.message_type()));
    o
}

fn validator(t: &TypeDef) -> String {
    let mut o = format!(
        "\ndef validate_{}(message: {}) -> None:\n    \"\"\"Raise InvalidMessageError naming the first rule the message breaks.\"\"\"\n",
        snake(&t.name),
        t.name
    );
    for f in &t.fields {
        let name = ident(&f.name);
        let invalid = |detail: String| {
            format!(
                "raise InvalidMessageError({}, {})",
                quoted(&f.name),
                quoted(&detail)
            )
        };
        if let Some(min) = f.min_items {
            let _ = writeln!(
                o,
                "    if len(message.{name}) < {min}:\n        {}",
                invalid(format!("`{}` needs at least {min} item(s)", f.name))
            );
        }
        if let Some(min) = f.min_length {
            let _ = writeln!(
                o,
                "    if len(message.{name}) < {min}:\n        {}",
                invalid(format!("`{}` needs at least {min} character(s)", f.name))
            );
        }
        if f.kind == Kind::Email {
            let test = if f.list {
                format!("not all(_is_email_address(a) for a in message.{name})")
            } else {
                format!("not _is_email_address(message.{name})")
            };
            let _ = writeln!(
                o,
                "    if {test}:\n        {}",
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
            .map(|f| format!("message.{} is None", ident(f)))
            .collect();
        let _ = writeln!(
            o,
            "    if {}:\n        raise InvalidMessageError({}, {})",
            absent.join(" and "),
            quoted(&one_of.report_as),
            quoted(&format!("one of {} is required", one_of.fields.join(", ")))
        );
    }
    o.push_str("\n\ndef _is_email_address(value: str) -> bool:\n    local, at, domain = value.partition(\"@\")\n    return (\n        bool(at)\n        and bool(local)\n        and \"@\" not in domain\n        and \".\" in domain\n        and not domain.startswith(\".\")\n        and not domain.endswith(\".\")\n        and not any(c.isspace() for c in value)\n    )\n");
    o
}

fn fixture_expr(s: &Schema, name: &str) -> String {
    let t = s.message_type();
    let fixture = s.fixture(name);
    let mut args = Vec::new();
    for f in &t.fields {
        match fixture.value(f) {
            Value::Absent => {}
            Value::Text(text) => args.push(format!("{}={}", ident(&f.name), quoted(text))),
            Value::List(items) => {
                let items: Vec<String> = items.iter().map(|i| format!("{}, ", quoted(i))).collect();
                args.push(format!(
                    "{}=({})",
                    ident(&f.name),
                    items.concat().trim_end()
                ));
            }
        }
    }
    format!("{}({})", t.name, args.join(", "))
}

fn contract(s: &Schema, package: &str) -> String {
    let port_name = &s.port.name;
    let op = snake(&s.operations[0].name);
    let receipt_id = snake(&s.receipt_type().fields[0].name);
    let errors: Vec<String> = crate::contract_errors(s)
        .iter()
        .map(|e| format!("{e}Error"))
        .collect();
    let mut o = format!(
        "# {HEADER}\n\"\"\"The contract every {port_name} adapter passes.\"\"\"\n\nfrom __future__ import annotations\n\nfrom {package} import {}, {port_name}, {}\n\n",
        s.message_type().name,
        errors.join(", ")
    );
    o.push_str("FIXTURES = {\n");
    for f in &s.fixtures {
        let _ = writeln!(o, "    {}: {},", quoted(&f.name), fixture_expr(s, &f.name));
    }
    let _ = writeln!(
        o,
        "}}\n\n\nclass {port_name}Contract:\n    \"\"\"Mix into a unittest.TestCase and implement make_sender; each case gets a new sender.\"\"\"\n\n    def make_sender(self) -> {port_name}:\n        raise NotImplementedError"
    );
    for case in &s.contract {
        let _ = writeln!(
            o,
            "\n    def test_{}(self) -> None:\n        sender = self.make_sender()",
            case.name
        );
        let send = |fixture: &str| format!("sender.{op}(FIXTURES[{}])", quoted(fixture));
        match &case.expect {
            Expect::Outcome(kind) if kind == "receipt" => {
                let _ = writeln!(
                    o,
                    "        receipt = {}\n        assert receipt.{receipt_id}",
                    send(&case.sends[0])
                );
            }
            Expect::Outcome(kind) => {
                let op_cmp = if kind == "same_receipt" { "==" } else { "!=" };
                let _ = writeln!(
                    o,
                    "        first = {}\n        second = {}\n        assert first.{receipt_id} {op_cmp} second.{receipt_id}",
                    send(&case.sends[0]),
                    send(&case.sends[1])
                );
            }
            Expect::Error { error, field } => {
                let _ = writeln!(
                    o,
                    "        try:\n            {}\n        except {error}Error as error:\n            assert error.field == {}\n        else:\n            raise AssertionError(\"want {error} on {field}\")",
                    send(&case.sends[0]),
                    quoted(field)
                );
            }
        }
    }
    o
}
