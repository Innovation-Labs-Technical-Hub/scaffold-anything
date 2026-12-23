# Spike: one port, one neutral schema, five languages

Throwaway code. It answers one question for the ports design and is not
product code.

**Question.** Can a provider-agnostic integration be described once in a
neutral schema, so that its interface, its errors and its contract tests are
rendered into idiomatic TypeScript, Go, Rust, Java and Python, and a
hand-written adapter in each language passes the same contract?

**Setup.**

- `schema/email-sender.toml`: the port `EmailSender` with two types
  (`EmailMessage`, `SendReceipt`), three errors (`InvalidMessage` with the
  broken field, `Rejected`, `Unavailable` which is retryable), one operation
  (`send`), validation rules (address format, at least one recipient,
  non-empty subject, a text or HTML body), eight message fixtures and eight
  contract cases.
- `renderer/`: the spike renderer (Rust, about 700 lines over five emitters).
  It writes, per language, the types, the error hierarchy, the port, a
  validator and the contract tests. Go and Rust output goes through `gofmt`
  and `rustfmt`.
- `languages/<language>/`: the rendered files (marked as generated) next to a
  hand-written **outbox adapter**: it validates the message, writes it as an
  `.eml` file into a directory, and returns the same receipt for the same
  idempotency key, the way a development mail catcher works. One adapter, five
  hand-written implementations.

| Language | Rendered shape | Contract runner |
| --- | --- | --- |
| TypeScript | interfaces with `readonly` fields, an abstract error class with a `kind` union, async port | `node:test`, one test per case |
| Go | structs, `*XxxError` types for `errors.As`, port with `context.Context`, empty string as absent | `emailporttest.RunEmailSenderContract(t, ...)` with subtests |
| Rust | structs with `Option`, one error enum with `retryable()`, a trait | a macro that expands to one `#[test]` per case |
| Java | records with `Optional`, a sealed exception hierarchy, an interface, a validator class | a runner returning failures (JUnit in real modules; the spike has no build tool) |
| Python | frozen keyword-only dataclasses, an exception hierarchy, a `Protocol` | a mixin for `unittest.TestCase` |

**Run.** `WORK=<scratch directory> ./run.sh`

## Result

```
PASS  rendered files in the repository are current
PASS  typescript: install
PASS  typescript: type-check
PASS  typescript: contract
PASS  go: format and vet
PASS  go: contract
PASS  rust: format and clippy
PASS  rust: contract
PASS  java: compile, all lint warnings as errors
PASS  java: contract
PASS  python: mypy --strict
PASS  python: contract
PASS  go: an adapter that skips validation fails the five refusal cases
```

Type checks: TypeScript 7.1 `tsc` with `strict`, `exactOptionalPropertyTypes`
and `noUncheckedIndexedAccess`; `go vet` and `gofmt`; `cargo clippy` with
`pedantic` as errors; `javac -Xlint:all -Werror` (Java 25); `mypy --strict`
2.5. Each language runs the eight contract cases against its adapter and all
pass. The last line shows the contract has teeth: an adapter that skips
validation fails exactly the five refusal cases.

What the first run found, all fixed in the renderer:

- Strict lints apply to generated code too: Clippy's pedantic set rejected
  `len() < 1`, `"".to_owned()`, match arms with the same body and type names
  without backticks in docs. A renderer must emit what each ecosystem's
  strictest common profile accepts, or every generated project starts with
  lint exceptions.
- Field names collide with keywords: `from` is reserved in Python and becomes
  `from_` (PEP 8). The renderer needs a keyword list per language.
- Naming conventions differ beyond case: Go wants `MessageID` and `HTMLBody`.
- One English doc string does not read well in every language's comment
  convention (Go starts with the identifier); schema docs are written as
  noun phrases so each emitter can build its sentence.

## What this means for the design

1. The neutral schema is our own small format (types, errors, operations,
   validation rules, fixtures, contract cases), not an IDL for wire protocols:
   ports are in-process interfaces. Existing IDLs (Protobuf, Smithy, TypeSpec)
   describe services on a wire and have no place for contract cases or
   per-language idioms such as `errors.As` or sealed hierarchies.
2. Contract cases are data in the schema, so every language runs the same
   cases. Fixtures are data too.
3. Validation rules are rendered once per language and called by adapters, so
   adapters do not re-implement them, and the contract checks they are called.
4. Rendering happens when this repository builds a module, not when a user
   generates a project. The rendered files are committed into the module
   source (marked generated), formatted with the ecosystem's pinned formatter,
   and checked for staleness in CI. Generated projects therefore never need our
   tool.
5. Each emitter is about 150 lines for one port shape; supporting more shapes
   (streams, pagination, several operations with their own errors) grows the
   emitters, which is why the schema must stay small and only grow with a real
   port that needs it.

Not covered: async in Rust and Python (the spike uses blocking calls; a real
port set needs one decision per language), cancellation and timeouts, a
network adapter against a real provider sandbox, and versioning a port when
its schema changes.

## Dependencies and licenses

Renderer: `serde`, `toml` (MIT or Apache-2.0). TypeScript: `typescript`
(Apache-2.0), `@types/node` (MIT), dev-only. Python type check: `mypy` (MIT),
run with `uvx`, not installed into the project. Go, Rust, Java and Python
adapters use only their standard libraries.
