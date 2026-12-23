//! TypeScript: interfaces, error classes, an async port, `node:test` contract.

use std::fmt::Write;

use crate::schema::{
    EMAIL_RULE, Expect, Field, HEADER, Kind, Schema, TypeDef, Value, camel, kebab, quoted,
};

pub fn render(schema: &Schema) -> Vec<(String, String)> {
    let base = kebab(&schema.port.name);
    vec![
        (format!("src/port/{base}.ts"), port(schema)),
        (
            format!("src/port/{base}-contract.ts"),
            contract(schema, &base),
        ),
    ]
}

fn field_type(field: &Field) -> &'static str {
    if field.list {
        "readonly string[]"
    } else {
        "string"
    }
}

fn port(s: &Schema) -> String {
    let mut o = format!("// {HEADER}\n\n");
    for t in &s.types {
        let _ = writeln!(o, "/** {} */\nexport interface {} {{", t.doc, t.name);
        for f in &t.fields {
            let optional = if f.optional { "?" } else { "" };
            let _ = writeln!(
                o,
                "  /** {} */\n  readonly {}{optional}: {};",
                f.doc,
                camel(&f.name),
                field_type(f)
            );
        }
        o.push_str("}\n\n");
    }
    let kinds: Vec<String> = s.errors.iter().map(|e| quoted(&e.name)).collect();
    let port_name = &s.port.name;
    let _ = writeln!(
        o,
        "/** Base class of every error of {port_name}. */\nexport abstract class {port_name}Error extends Error {{\n  abstract readonly kind: {};\n  abstract readonly retryable: boolean;\n}}\n",
        kinds.join(" | ")
    );
    for e in &s.errors {
        let class = format!("{}Error", e.name);
        let _ = writeln!(
            o,
            "/** {} */\nexport class {class} extends {port_name}Error {{",
            e.doc
        );
        let _ = writeln!(
            o,
            "  readonly kind = {} as const;\n  readonly retryable = {};",
            quoted(&e.name),
            e.retryable
        );
        if e.has_field {
            o.push_str("  readonly field: string;\n\n  constructor(field: string, detail: string) {\n    super(detail);\n    this.name = ");
            let _ = writeln!(
                o,
                "{};\n    this.field = field;\n  }}\n}}\n",
                quoted(&class)
            );
        } else {
            let _ = writeln!(
                o,
                "\n  constructor(detail: string) {{\n    super(detail);\n    this.name = {};\n  }}\n}}\n",
                quoted(&class)
            );
        }
    }
    let _ = writeln!(o, "/** {} */\nexport interface {port_name} {{", s.port.doc);
    for op in &s.operations {
        let _ = writeln!(
            o,
            "  /** {} */\n  {}(message: {}): Promise<{}>;",
            op.doc,
            camel(&op.name),
            op.input,
            op.output
        );
    }
    o.push_str("}\n\n");
    o.push_str(&validator(s.message_type()));
    o
}

fn validator(t: &TypeDef) -> String {
    let mut o = format!(
        "/** Throws InvalidMessageError when `message` breaks a rule of the contract. */\nexport function validate{}(message: {}): void {{\n",
        t.name, t.name
    );
    for f in &t.fields {
        let name = camel(&f.name);
        let at = format!("message.{name}");
        if let Some(min) = f.min_items {
            let _ = writeln!(
                o,
                "  if ({at}.length < {min}) {{\n    throw new InvalidMessageError({}, \"`{name}` needs at least {min} item(s)\");\n  }}",
                quoted(&f.name)
            );
        }
        if let Some(min) = f.min_length {
            let _ = writeln!(
                o,
                "  if ({at}.length < {min}) {{\n    throw new InvalidMessageError({}, \"`{name}` needs at least {min} character(s)\");\n  }}",
                quoted(&f.name)
            );
        }
        if f.kind == Kind::Email {
            let test = if f.list {
                format!("!{at}.every(isEmailAddress)")
            } else {
                format!("!isEmailAddress({at})")
            };
            let _ = writeln!(
                o,
                "  if ({test}) {{\n    throw new InvalidMessageError({}, \"`{name}` must be an email address: {EMAIL_RULE}\");\n  }}",
                quoted(&f.name)
            );
        }
    }
    if let Some(one_of) = &t.one_of {
        let absent: Vec<String> = one_of
            .fields
            .iter()
            .map(|f| format!("message.{} === undefined", camel(f)))
            .collect();
        let _ = writeln!(
            o,
            "  if ({}) {{\n    throw new InvalidMessageError({}, \"one of {} is required\");\n  }}",
            absent.join(" && "),
            quoted(&one_of.report_as),
            one_of.fields.join(", ")
        );
    }
    o.push_str("}\n\nfunction isEmailAddress(value: string): boolean {\n  const at = value.indexOf(\"@\");\n  const domain = value.slice(at + 1);\n  return (\n    at > 0 &&\n    at === value.lastIndexOf(\"@\") &&\n    domain.includes(\".\") &&\n    !domain.startsWith(\".\") &&\n    !domain.endsWith(\".\") &&\n    !/\\s/.test(value)\n  );\n}\n");
    o
}

fn fixture_literal(s: &Schema, name: &str) -> String {
    let t = s.message_type();
    let fixture = s.fixture(name);
    let mut parts = Vec::new();
    for f in &t.fields {
        match fixture.value(f) {
            Value::Absent => {}
            Value::Text(text) => parts.push(format!("{}: {}", camel(&f.name), quoted(text))),
            Value::List(items) => {
                let items: Vec<String> = items.iter().map(|i| quoted(i)).collect();
                parts.push(format!("{}: [{}]", camel(&f.name), items.join(", ")));
            }
        }
    }
    format!("{{ {} }}", parts.join(", "))
}

fn contract(s: &Schema, base: &str) -> String {
    let port_name = &s.port.name;
    let t = s.message_type();
    let receipt_id = camel(&s.receipt_type().fields[0].name);
    let op = camel(&s.operations[0].name);
    let errors = crate::contract_errors(s)
        .iter()
        .map(|e| format!("{e}Error"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut o = format!(
        "// {HEADER}\n\nimport assert from \"node:assert/strict\";\nimport {{ test }} from \"node:test\";\n\nimport {{ type {}, type {port_name}, {errors} }} from \"./{base}.ts\";\n\n",
        t.name
    );
    o.push_str("const fixtures = {\n");
    for f in &s.fixtures {
        let _ = writeln!(o, "  {}: {},", camel(&f.name), fixture_literal(s, &f.name));
    }
    let _ = writeln!(o, "}} satisfies Record<string, {}>;\n", t.name);
    let _ = writeln!(
        o,
        "/** Registers every contract case for an adapter; each case gets a new sender. */\nexport function {}Contract(newSender: () => {port_name} | Promise<{port_name}>): void {{",
        camel(port_name)
    );
    for case in &s.contract {
        let _ = writeln!(
            o,
            "  test({}, async () => {{\n    const sender = await newSender();",
            quoted(&case.name)
        );
        let sends: Vec<String> = case
            .sends
            .iter()
            .map(|f| format!("sender.{op}(fixtures.{})", camel(f)))
            .collect();
        match &case.expect {
            Expect::Outcome(kind) if kind == "receipt" => {
                let _ = writeln!(
                    o,
                    "    const receipt = await {};\n    assert.ok(receipt.{receipt_id}.length > 0);",
                    sends[0]
                );
            }
            Expect::Outcome(kind) => {
                let assertion = if kind == "same_receipt" {
                    "equal"
                } else {
                    "notEqual"
                };
                let _ = writeln!(
                    o,
                    "    const first = await {};\n    const second = await {};\n    assert.{assertion}(second.{receipt_id}, first.{receipt_id});",
                    sends[0], sends[1]
                );
            }
            Expect::Error { error, field } => {
                let _ = writeln!(
                    o,
                    "    await assert.rejects({}, (error: unknown) => error instanceof {error}Error && error.field === {});",
                    sends[0],
                    quoted(field)
                );
            }
        }
        o.push_str("  });\n");
    }
    o.push_str("}\n");
    o
}
