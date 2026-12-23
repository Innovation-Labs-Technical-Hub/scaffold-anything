//! Go: structs, error types for `errors.As`, a port with `context.Context`,
//! and a contract package for `testing`.

use std::fmt::Write;

use crate::schema::{
    EMAIL_RULE, Expect, HEADER, Kind, Schema, TypeDef, Value, go_exported, quoted, snake,
};

pub fn render(schema: &Schema) -> Vec<(String, String)> {
    let package = package_name(schema);
    vec![
        (format!("{package}/port.go"), port(schema, &package)),
        (
            format!("{package}/{package}test/contract.go"),
            contract(schema, &package),
        ),
    ]
}

fn package_name(schema: &Schema) -> String {
    // EmailSender -> emailport: Go package names are short, lowercase, one word.
    let first = crate::schema::words(&schema.port.name)[0].clone();
    format!("{first}port")
}

fn port(s: &Schema, package: &str) -> String {
    let mut o = format!(
        "// Code generated from schema/email-sender.toml by the port renderer. DO NOT EDIT.\n\n// Package {package} declares the {} port, which {}\npackage {package}\n\nimport (\n\t\"context\"\n\t\"strings\"\n\t\"unicode\"\n)\n\n",
        s.port.name,
        lower_first(&s.port.doc)
    );
    let _ = HEADER;
    for t in &s.types {
        let _ = writeln!(
            o,
            "// {} is {}\ntype {} struct {{",
            t.name,
            lower_first(&t.doc),
            t.name
        );
        for f in &t.fields {
            let go_type = if f.list { "[]string" } else { "string" };
            let absent = if f.optional {
                " Empty means absent."
            } else {
                ""
            };
            let _ = writeln!(
                o,
                "\t// {} is the {}{absent}\n\t{} {go_type}",
                go_exported(&f.name),
                lower_first(&f.doc),
                go_exported(&f.name)
            );
        }
        o.push_str("}\n\n");
    }
    for e in &s.errors {
        let name = format!("{}Error", e.name);
        let _ = writeln!(o, "// {name} reports: {}\ntype {name} struct {{", e.doc);
        if e.has_field {
            o.push_str("\t// Field names the field whose rule was broken.\n\tField string\n");
        }
        o.push_str("\t// Detail explains the error to a person.\n\tDetail string\n}\n\n");
        let _ = writeln!(
            o,
            "func (e *{name}) Error() string {{ return {} + e.Detail }}\n",
            quoted(&format!("{}: ", snake(&e.name).replace('_', " ")))
        );
        let _ = writeln!(
            o,
            "// Retryable tells whether the same call may succeed later.\nfunc (e *{name}) Retryable() bool {{ return {} }}\n",
            e.retryable
        );
    }
    let _ = writeln!(
        o,
        "// {} {}\ntype {} interface {{",
        s.port.name,
        lower_first(&s.port.doc),
        s.port.name
    );
    for op in &s.operations {
        let _ = writeln!(
            o,
            "\t// {} {}\n\t{}(ctx context.Context, message {}) ({}, error)",
            go_exported(&op.name),
            lower_first(&op.doc),
            go_exported(&op.name),
            op.input,
            op.output
        );
    }
    o.push_str("}\n\n");
    o.push_str(&validator(s.message_type()));
    o
}

/// Lowercases the first letter of a sentence, unless it starts an acronym.
fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    let acronym = text.chars().nth(1).is_some_and(|c| c.is_ascii_uppercase());
    match chars.next() {
        Some(first) if !acronym => first.to_ascii_lowercase().to_string() + chars.as_str(),
        _ => text.to_owned(),
    }
}

fn validator(t: &TypeDef) -> String {
    let mut o = format!(
        "// Validate{0} returns an *InvalidMessageError when message breaks a rule of the contract.\nfunc Validate{0}(message {0}) error {{\n",
        t.name
    );
    for f in &t.fields {
        let name = go_exported(&f.name);
        let invalid = |detail: String| {
            format!(
                "&InvalidMessageError{{Field: {}, Detail: {}}}",
                quoted(&f.name),
                quoted(&detail)
            )
        };
        if let Some(min) = f.min_items {
            let _ = writeln!(
                o,
                "\tif len(message.{name}) < {min} {{\n\t\treturn {}\n\t}}",
                invalid(format!("`{}` needs at least {min} item(s)", f.name))
            );
        }
        if let Some(min) = f.min_length {
            let _ = writeln!(
                o,
                "\tif len(message.{name}) < {min} {{\n\t\treturn {}\n\t}}",
                invalid(format!("`{}` needs at least {min} character(s)", f.name))
            );
        }
        if f.kind == Kind::Email {
            let detail = invalid(format!(
                "`{}` must be an email address: {EMAIL_RULE}",
                f.name
            ));
            if f.list {
                let _ = writeln!(
                    o,
                    "\tfor _, address := range message.{name} {{\n\t\tif !isEmailAddress(address) {{\n\t\t\treturn {detail}\n\t\t}}\n\t}}"
                );
            } else {
                let _ = writeln!(
                    o,
                    "\tif !isEmailAddress(message.{name}) {{\n\t\treturn {detail}\n\t}}"
                );
            }
        }
    }
    if let Some(one_of) = &t.one_of {
        let absent: Vec<String> = one_of
            .fields
            .iter()
            .map(|f| format!("message.{} == \"\"", go_exported(f)))
            .collect();
        let _ = writeln!(
            o,
            "\tif {} {{\n\t\treturn &InvalidMessageError{{Field: {}, Detail: {}}}\n\t}}",
            absent.join(" && "),
            quoted(&one_of.report_as),
            quoted(&format!("one of {} is required", one_of.fields.join(", ")))
        );
    }
    o.push_str("\treturn nil\n}\n\nfunc isEmailAddress(value string) bool {\n\tat := strings.Index(value, \"@\")\n\tdomain := value[at+1:]\n\treturn at > 0 &&\n\t\tat == strings.LastIndex(value, \"@\") &&\n\t\tstrings.Contains(domain, \".\") &&\n\t\t!strings.HasPrefix(domain, \".\") &&\n\t\t!strings.HasSuffix(domain, \".\") &&\n\t\t!strings.ContainsFunc(value, unicode.IsSpace)\n}\n");
    o
}

fn fixture_literal(s: &Schema, name: &str, package: &str) -> String {
    let t = s.message_type();
    let fixture = s.fixture(name);
    let mut parts = Vec::new();
    for f in &t.fields {
        match fixture.value(f) {
            Value::Absent => {}
            Value::Text(text) => parts.push(format!("{}: {}", go_exported(&f.name), quoted(text))),
            Value::List(items) => {
                let items: Vec<String> = items.iter().map(|i| quoted(i)).collect();
                parts.push(format!(
                    "{}: []string{{{}}}",
                    go_exported(&f.name),
                    items.join(", ")
                ));
            }
        }
    }
    format!("{package}.{}{{{}}}", t.name, parts.join(", "))
}

fn contract(s: &Schema, package: &str) -> String {
    let port_name = &s.port.name;
    let op = go_exported(&s.operations[0].name);
    let receipt_id = go_exported(&s.receipt_type().fields[0].name);
    let module = &s.targets.go_module;
    let mut o = format!(
        "// Code generated from schema/email-sender.toml by the port renderer. DO NOT EDIT.\n\n// Package {package}test holds the contract every {port_name} adapter passes.\npackage {package}test\n\nimport (\n\t\"context\"\n\t\"errors\"\n\t\"testing\"\n\n\t\"{module}/{package}\"\n)\n\n"
    );
    let _ = writeln!(
        o,
        "// Run{port_name}Contract runs every contract case; each case gets a new sender.\nfunc Run{port_name}Contract(t *testing.T, newSender func(t *testing.T) {package}.{port_name}) {{\n\tt.Helper()\n\tctx := context.Background()"
    );
    for case in &s.contract {
        let _ = writeln!(
            o,
            "\tt.Run({}, func(t *testing.T) {{\n\t\tsender := newSender(t)",
            quoted(&case.name)
        );
        let send =
            |fixture: &str| format!("sender.{op}(ctx, {})", fixture_literal(s, fixture, package));
        match &case.expect {
            Expect::Outcome(kind) if kind == "receipt" => {
                let _ = writeln!(
                    o,
                    "\t\treceipt, err := {}\n\t\tif err != nil {{\n\t\t\tt.Fatalf(\"send failed: %v\", err)\n\t\t}}\n\t\tif receipt.{receipt_id} == \"\" {{\n\t\t\tt.Fatal(\"the receipt has no id\")\n\t\t}}",
                    send(&case.sends[0])
                );
            }
            Expect::Outcome(kind) => {
                let wrong = if kind == "same_receipt" { "!=" } else { "==" };
                let _ = writeln!(
                    o,
                    "\t\tfirst, err := {}\n\t\tif err != nil {{\n\t\t\tt.Fatalf(\"first send failed: %v\", err)\n\t\t}}\n\t\tsecond, err := {}\n\t\tif err != nil {{\n\t\t\tt.Fatalf(\"second send failed: %v\", err)\n\t\t}}\n\t\tif first.{receipt_id} {wrong} second.{receipt_id} {{\n\t\t\tt.Fatalf(\"receipts %q and %q break the rule {}\", first.{receipt_id}, second.{receipt_id})\n\t\t}}",
                    send(&case.sends[0]),
                    send(&case.sends[1]),
                    kind
                );
            }
            Expect::Error { error, field } => {
                let _ = writeln!(
                    o,
                    "\t\t_, err := {}\n\t\tvar got *{package}.{error}Error\n\t\tif !errors.As(err, &got) || got.Field != {} {{\n\t\t\tt.Fatalf(\"want {error} on {field}, got %v\", err)\n\t\t}}",
                    send(&case.sends[0]),
                    quoted(field)
                );
            }
        }
        o.push_str("\t})\n");
    }
    o.push_str("}\n");
    o
}
