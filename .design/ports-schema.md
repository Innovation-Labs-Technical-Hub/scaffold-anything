# Ports schema

When the user asks for provider-agnostic integrations, each integration (email,
payments, object storage, ...) is a **port**: an interface the application
depends on, with adapters per provider behind it. The port is described once,
in a neutral schema, and rendered into each language. Evidence:
[ports spike](../spikes/ports-email/README.md) (TypeScript, Go, Rust, Java and
Python, all type-checked, all passing the same eight contract cases).

## Where things live

```text
ports/<port>.toml                  in this repository: the neutral schema, one per port
modules/feature/ports/<port>/      rendered port per language, committed, marked generated
modules/provider/<port>/<provider>/<language>/   hand-written adapter per provider and language
```

Rendering runs when this repository builds its modules (`cargo xtask ports`,
planned), not when a user generates a project. The rendered code is formatted
with the ecosystem's pinned formatter, committed, and checked for staleness in
CI. A generated project receives plain source files and never needs this tool.
In the generated project the schema is copied to `contracts/ports/` for
reference.

## What the schema holds

| Section | Holds | Rendered into |
| --- | --- | --- |
| `port` | name, purpose | the interface or trait |
| `types` | records with fields: kind (`string`, `email`, more as needed), list, optional, simple constraints | structs, records, interfaces, dataclasses |
| `errors` | named errors, whether they carry a field, whether retryable | an error hierarchy per idiom: sealed classes, an enum, `errors.As` types |
| `operations` | name, input, output | methods |
| validation rules | constraints on fields, one-of groups | one validator function that adapters call |
| `fixtures` | example inputs | test data |
| `contract` | cases: inputs sent and the expected outcome | one test per case in the language's test framework |

The schema is our own small TOML format, not an IDL for wire protocols.
Ports are in-process interfaces; Protobuf, Smithy and TypeSpec describe
services on a wire and have no place for contract cases or for per-language
error idioms. Decision: [0010](decisions/0010-neutral-port-schema.md).

## Idioms per language

| Language | Port | Errors | Optional | Contract tests |
| --- | --- | --- | --- | --- |
| TypeScript | `interface`, async methods | abstract class with a `kind` union, one subclass each | `?:` | `node:test` or Vitest, one test per case |
| Go | `interface` with `context.Context` | `*XxxError` types for `errors.As` | empty value | `RunXxxContract(t, newAdapter)` with subtests |
| Rust | trait | one enum with `retryable()` | `Option` | macro expanding to one `#[test]` per case |
| Java | interface | sealed exception hierarchy | `Optional` | JUnit dynamic tests from one abstract class |
| Python | `Protocol` | exception hierarchy | `None` | mixin for `unittest` or pytest |

Keyword clashes are renamed per language (`from` → `from_` in Python), and
names follow each ecosystem's conventions (`MessageID`, `HTMLBody` in Go).
Rendered code must pass the strictest lint profile the generated project uses;
the spike found four Clippy pedantic findings before it did.

## Growth rule

The schema grows only when a real port needs it (streams, pagination,
several operations with their own errors, async in Rust and Python). Each
addition comes with a change to every emitter and a contract case that uses
it.
