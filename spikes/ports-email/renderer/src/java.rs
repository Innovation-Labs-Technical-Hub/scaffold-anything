//! Java: records, a sealed exception hierarchy, an interface, a validator and
//! a contract runner (plain Java: the spike has no build tool or JUnit).

use std::fmt::Write;

use crate::schema::{EMAIL_RULE, Expect, HEADER, Kind, Schema, TypeDef, Value, camel, quoted};

pub fn render(schema: &Schema) -> Vec<(String, String)> {
    let package = &schema.targets.java_package;
    let main = format!("src/main/java/{}", package.replace('.', "/"));
    let test = format!("src/test/java/{}", package.replace('.', "/"));
    let port_name = &schema.port.name;
    let mut files = Vec::new();
    for t in &schema.types {
        files.push((format!("{main}/{}.java", t.name), record(schema, t)));
    }
    files.push((
        format!("{main}/{port_name}Exception.java"),
        exceptions_base(schema),
    ));
    for e in &schema.errors {
        files.push((
            format!("{main}/{}Exception.java", e.name),
            exception(schema, e),
        ));
    }
    files.push((format!("{main}/{port_name}.java"), interface(schema)));
    files.push((
        format!("{main}/{}Validator.java", schema.message_type().name),
        validator(schema, schema.message_type()),
    ));
    files.push((format!("{test}/{port_name}Contract.java"), contract(schema)));
    files
}

fn head(s: &Schema) -> String {
    format!("// {HEADER}\n\npackage {};\n\n", s.targets.java_package)
}

fn java_type(f: &crate::schema::Field) -> String {
    let base = if f.list { "List<String>" } else { "String" };
    if f.optional {
        format!("Optional<{base}>")
    } else {
        base.to_owned()
    }
}

fn record(s: &Schema, t: &TypeDef) -> String {
    let mut o = head(s);
    let uses_list = t.fields.iter().any(|f| f.list);
    let uses_optional = t.fields.iter().any(|f| f.optional);
    if uses_list {
        o.push_str("import java.util.List;\n");
    }
    o.push_str("import java.util.Objects;\n");
    if uses_optional {
        o.push_str("import java.util.Optional;\n");
    }
    let _ = write!(o, "\n/**\n * {}\n *\n", t.doc);
    for f in &t.fields {
        let _ = writeln!(o, " * @param {} {}", camel(&f.name), f.doc);
    }
    let components: Vec<String> = t
        .fields
        .iter()
        .map(|f| format!("{} {}", java_type(f), camel(&f.name)))
        .collect();
    let _ = writeln!(
        o,
        " */\npublic record {}({}) {{\n    /** Rejects null components and copies lists. */\n    public {} {{",
        t.name,
        components.join(", "),
        t.name
    );
    for f in &t.fields {
        let name = camel(&f.name);
        if f.list {
            let _ = writeln!(o, "        {name} = List.copyOf({name});");
        } else {
            let _ = writeln!(
                o,
                "        Objects.requireNonNull({name}, {});",
                quoted(&name)
            );
        }
    }
    o.push_str("    }\n}\n");
    o
}

fn exceptions_base(s: &Schema) -> String {
    let permits: Vec<String> = s
        .errors
        .iter()
        .map(|e| format!("{}Exception", e.name))
        .collect();
    format!(
        "{}/** Base of every error of {}. */\npublic abstract sealed class {}Exception extends RuntimeException\n        permits {} {{\n    private static final long serialVersionUID = 1L;\n\n    /** Creates the error with a detail for a person. */\n    protected {}Exception(String detail) {{\n        super(detail);\n    }}\n\n    /** Whether the same call may succeed later. */\n    public abstract boolean retryable();\n}}\n",
        head(s),
        s.port.name,
        s.port.name,
        permits.join(", "),
        s.port.name
    )
}

fn exception(s: &Schema, e: &crate::schema::ErrorDef) -> String {
    let class = format!("{}Exception", e.name);
    let mut o = head(s);
    let _ = writeln!(
        o,
        "/** {} */\npublic final class {class} extends {}Exception {{\n    private static final long serialVersionUID = 1L;\n",
        e.doc, s.port.name
    );
    if e.has_field {
        let _ = writeln!(
            o,
            "    private final String field;\n\n    /** Creates the error for a field and a detail for a person. */\n    public {class}(String field, String detail) {{\n        super(detail);\n        this.field = field;\n    }}\n\n    /** The field whose rule was broken. */\n    public String field() {{\n        return field;\n    }}\n"
        );
    } else {
        let _ = writeln!(
            o,
            "    /** Creates the error with a detail for a person. */\n    public {class}(String detail) {{\n        super(detail);\n    }}\n"
        );
    }
    let _ = writeln!(
        o,
        "    @Override\n    public boolean retryable() {{\n        return {};\n    }}\n}}",
        e.retryable
    );
    o
}

fn interface(s: &Schema) -> String {
    let mut o = head(s);
    let _ = writeln!(
        o,
        "/** {} */\npublic interface {} {{",
        s.port.doc, s.port.name
    );
    for op in &s.operations {
        let _ = writeln!(
            o,
            "    /**\n     * {}\n     *\n     * @param message the message\n     * @return the receipt\n     * @throws {}Exception when the message is refused or cannot be sent\n     */\n    {} {}({} message);",
            op.doc,
            s.port.name,
            op.output,
            camel(&op.name),
            op.input
        );
    }
    o.push_str("}\n");
    o
}

fn validator(s: &Schema, t: &TypeDef) -> String {
    let mut o = head(s);
    let _ = writeln!(
        o,
        "/** Checks every rule of the contract on a {0}. */\npublic final class {0}Validator {{\n    private {0}Validator() {{}}\n\n    /**\n     * Throws when the message breaks a rule.\n     *\n     * @param message the message to check\n     * @throws InvalidMessageException naming the first broken rule\n     */\n    public static void validate({0} message) {{",
        t.name
    );
    for f in &t.fields {
        let name = camel(&f.name);
        let invalid = |detail: String| {
            format!(
                "throw new InvalidMessageException({}, {});",
                quoted(&f.name),
                quoted(&detail)
            )
        };
        if let Some(min) = f.min_items {
            let _ = writeln!(
                o,
                "        if (message.{name}().size() < {min}) {{\n            {}\n        }}",
                invalid(format!("`{name}` needs at least {min} item(s)"))
            );
        }
        if let Some(min) = f.min_length {
            let _ = writeln!(
                o,
                "        if (message.{name}().length() < {min}) {{\n            {}\n        }}",
                invalid(format!("`{name}` needs at least {min} character(s)"))
            );
        }
        if f.kind == Kind::Email {
            let test = if f.list {
                format!(
                    "!message.{name}().stream().allMatch({}Validator::isEmailAddress)",
                    t.name
                )
            } else {
                format!("!isEmailAddress(message.{name}())")
            };
            let _ = writeln!(
                o,
                "        if ({test}) {{\n            {}\n        }}",
                invalid(format!("`{name}` must be an email address: {EMAIL_RULE}"))
            );
        }
    }
    if let Some(one_of) = &t.one_of {
        let absent: Vec<String> = one_of
            .fields
            .iter()
            .map(|f| format!("message.{}().isEmpty()", camel(f)))
            .collect();
        let _ = writeln!(
            o,
            "        if ({}) {{\n            throw new InvalidMessageException({}, {});\n        }}",
            absent.join(" && "),
            quoted(&one_of.report_as),
            quoted(&format!("one of {} is required", one_of.fields.join(", ")))
        );
    }
    o.push_str("    }\n\n    private static boolean isEmailAddress(String value) {\n        int at = value.indexOf('@');\n        String domain = value.substring(at + 1);\n        return at > 0\n                && at == value.lastIndexOf('@')\n                && domain.contains(\".\")\n                && !domain.startsWith(\".\")\n                && !domain.endsWith(\".\")\n                && value.chars().noneMatch(Character::isWhitespace);\n    }\n}\n");
    o
}

fn fixture_expr(s: &Schema, name: &str) -> String {
    let t = s.message_type();
    let fixture = s.fixture(name);
    let args: Vec<String> = t
        .fields
        .iter()
        .map(|f| {
            let value = match fixture.value(f) {
                Value::Absent => return "Optional.empty()".to_owned(),
                Value::Text(text) => quoted(text),
                Value::List(items) => format!(
                    "List.of({})",
                    items
                        .iter()
                        .map(|i| quoted(i))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            };
            if f.optional {
                format!("Optional.of({value})")
            } else {
                value
            }
        })
        .collect();
    format!("new {}({})", t.name, args.join(", "))
}

fn contract(s: &Schema) -> String {
    let port_name = &s.port.name;
    let op = camel(&s.operations[0].name);
    let receipt_id = camel(&s.receipt_type().fields[0].name);
    let mut o = head(s);
    let _ = writeln!(
        o,
        "import java.util.ArrayList;\nimport java.util.List;\nimport java.util.Optional;\nimport java.util.function.Supplier;\n\n/** The contract every {port_name} adapter passes. Each case gets a new sender. */\npublic final class {port_name}Contract {{\n    private {port_name}Contract() {{}}\n\n    /**\n     * Runs every case.\n     *\n     * @param newSender makes a new sender for each case\n     * @return the failures, empty when the adapter passes\n     */\n    public static List<String> run(Supplier<{port_name}> newSender) {{\n        List<String> failures = new ArrayList<>();"
    );
    for case in &s.contract {
        let send = |fixture: &str| format!("sender.{op}({})", fixture_expr(s, fixture));
        let _ = writeln!(
            o,
            "        try {{\n            {port_name} sender = newSender.get();"
        );
        match &case.expect {
            Expect::Outcome(kind) if kind == "receipt" => {
                let _ = writeln!(
                    o,
                    "            if ({}.{receipt_id}().isEmpty()) {{\n                failures.add({});\n            }}",
                    send(&case.sends[0]),
                    quoted(&format!("{}: the receipt has no id", case.name))
                );
            }
            Expect::Outcome(kind) => {
                let wrong = if kind == "same_receipt" { "!" } else { "" };
                let _ = writeln!(
                    o,
                    "            String first = {}.{receipt_id}();\n            String second = {}.{receipt_id}();\n            if ({wrong}first.equals(second)) {{\n                failures.add({} + first + \" / \" + second);\n            }}",
                    send(&case.sends[0]),
                    send(&case.sends[1]),
                    quoted(&format!("{}: ", case.name))
                );
            }
            Expect::Error { error, field } => {
                let _ = writeln!(
                    o,
                    "            try {{\n                {};\n                failures.add({});\n            }} catch ({error}Exception e) {{\n                if (!e.field().equals({})) {{\n                    failures.add({} + e.field());\n                }}\n            }}",
                    send(&case.sends[0]),
                    quoted(&format!("{}: no error", case.name)),
                    quoted(field),
                    quoted(&format!("{}: wrong field ", case.name))
                );
            }
        }
        let _ = writeln!(
            o,
            "        }} catch (RuntimeException e) {{\n            failures.add({} + e);\n        }}",
            quoted(&format!("{}: ", case.name))
        );
    }
    o.push_str("        return failures;\n    }\n}\n");
    o
}
