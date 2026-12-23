# Spike: template sources that stay real projects

Throwaway code. It answers one question for the module design and is not
product code.

**Question.** Can a template module be a working project that its own
ecosystem's tools open, lint, build and test, and still become a project with
the user's names? How does that compare with the usual placeholder templates?

**Setup.** The same small project in three ecosystems whose identity reaches
into source code: Go (module path in `go.mod` and in every import), Java
(package names and the directory tree that mirrors them), TypeScript (scoped
package names in `package.json`, in imports and in the lock file). Each is
written two ways:

- `real/`: a real project written with a **sample identity**
  (`scaffold-sample`, `ScaffoldSample`, `org.example.scaffoldsample`,
  `example.com/scaffold-sample`) plus `scaffold-module.toml`, a rename table
  from each sample spelling to an answer. The renderer applies the table to
  contents and paths, longest sample first, then fails if any spelling of the
  sample survived.
- `placeholder/`: the same files with `{{ key }}` placeholders in contents and
  directory names, the style of cookiecutter, copier or cargo-generate.

`answers.toml` holds the answers (`Order Desk`, a Go module path, a Java
group). `renderer/` is the spike renderer (Rust). `run.sh` checks each source
as written, renders it, and checks the rendered project with the ecosystem's
tools: `go vet`, `go test`, `gofmt`; `javac -Xlint:all -Werror` and the test;
`npm install`, `tsc -b` (TypeScript 7.1), `node --test` and running the app.

**Run.** `WORK=<empty scratch directory> ./run.sh`

## Result

```
PASS  real source, go, as written
PASS  real source, go, render
PASS  real source, go, rendered project
FAIL  placeholder source, go, as written
PASS  placeholder source, go, render
PASS  placeholder source, go, rendered project
PASS  real source, java, as written
PASS  real source, java, render
PASS  real source, java, rendered project
FAIL  placeholder source, java, as written
PASS  placeholder source, java, render
PASS  placeholder source, java, rendered project
PASS  real source, ts, as written
PASS  real source, ts, render
PASS  real source, ts, rendered project
FAIL  placeholder source, ts, as written
PASS  placeholder source, ts, render
PASS  placeholder source, ts, rendered project
PASS  an incomplete rename table is refused, naming the lines
```

The placeholder sources fail at the first tool: `go.mod:1: usage: module
module/path`, `javac: invalid flag: src/test/java/{{`, and npm's
`EINVALIDPACKAGENAME` for `@{{ slug }}/greeting`. They cannot be linted,
type-checked, tested or opened in an IDE with working navigation until they are
rendered, so their errors are found only by rendering every combination.

The real sources pass every check as written and after rendering. The Java
package directory moves from `org/example/scaffoldsample` to
`com/acme/orderdesk` through the same table, and the TypeScript lock file is
renamed consistently, so `npm install` accepts it. A table that misses
spellings stops the render and lists every file and line that still holds the
sample identity.

## Comparison

| | Real project with a rename table | Placeholders in text |
| --- | --- | --- |
| Source opens, lints, builds and tests with the ecosystem's tools | Yes | No |
| IDE navigation and refactoring while authoring | Yes | No |
| Dependency update bots work on the source | Yes (real lock files) | No |
| Leftover detection | Yes: sample spellings are searched after rendering | Partial: unreplaced `{{` can be searched, misspelled keys cannot |
| Conditional content (a block only when an option is chosen) | Not in source files: by modules and structural merges | Inline `{% if %}`, the reason such templates become unreadable |
| Risk | A sample word that is also a real word gets renamed: use sample tokens that appear nowhere else | Template syntax collides with code (`{{ }}` in JSX, Go templates, Helm) |

A third way was considered without code: keep identity out of source files
and set it only in manifests through the structural merger. It works for
`package.json` names but not for Go imports, Java packages or Kotlin, whose
identity is in every source file, so it cannot be the general rule.

## What this means for the design

1. Modules are real projects with a sample identity and a rename table in
   their manifest. Placeholders are not allowed in module sources.
2. Choices never live inside a file as conditions. A difference between
   options is a different module, or a fragment merged by structure.
3. Each module's own checks (its ecosystem's lint, build and tests) run on the
   module source in CI, cheaply, before any combination is generated.
4. The engine runs the leftover search after every render and fails
   generation when a sample spelling survives. The spellings are derived from
   one sample identity, the same for every module, so a module cannot forget
   one.
5. Sample tokens must not collide with real words or package names; the
   catalog check refuses a module whose dependencies contain a sample token.

Not covered: binary files with an embedded identity (app icons, signing
configuration), Xcode project files (the identity appears in a generated
project format and needs a test of its own in the native iOS phase) and
Android `applicationId` rules (lowercase segments, no hyphens), which need one
more derived spelling.

## Dependencies and licenses

Renderer: `serde` and `toml` (both MIT or Apache-2.0). TypeScript sample:
`typescript` (Apache-2.0) and `@types/node` (MIT), dev-only.
