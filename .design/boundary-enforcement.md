# Boundary enforcement

Principles that can be checked are checked by a tool that fails the build.
Two boundaries matter in every back end: the **layer** boundary (domain does
not import infrastructure or frameworks) and the **module** boundary (one
module does not reach inside another; it uses the other's public API).

Tools named here come from the [stack catalog](stack-catalog.md) where the
owner chose one; the others are proposals, marked *proposal*, to be confirmed
when that language's phase starts.

| Ecosystem | Layer boundary | Module boundary | Notes |
| --- | --- | --- | --- |
| TypeScript | dependency-cruiser rules: `domain` imports only itself and the kernel; `application` knows no adapter | each module is a workspace package whose `exports` expose only its public entry; dependency-cruiser forbids deep imports and relative paths across packages | Syntax that goes around imports (`process`, `fetch`, `eval`, `globalThis`, dynamic imports) is refused by Biome: its own rules, and one GritQL plugin for what they do not cover. No ESLint is needed. Biome's rules can be silenced by a comment and pass over some files, so a script of the project (`tools/lint/module-files.mjs`) refuses such comments and files in modules |
| TypeScript apps | dependency-cruiser rules for a feature with layers: `domain` imports the contract only; `application` adds TanStack Query and knows no adapter; only `src/composition.ts` knows adapters | features meet in the screens and are used through their `index.ts` | What keeps a session or signs in is imported by adapters only. Biome refuses requests, web storage and modules of the phone by name everywhere but in the files that are for them, also through a global object. |
| Go | `depguard` (in golangci-lint) denies infrastructure and framework imports in `domain` packages | Go `internal/` directories: the compiler refuses imports from outside the module's tree | Both run in `golangci-lint run`. It passes over files of another system or build in silence, so an app for several systems is linted for each, and a file that no build has is refused |
| Rust | each layer is a crate; a domain crate has no infrastructure dependency (*proposal*: `cargo-deny` `bans` with `wrappers` so only infrastructure crates may depend on `sqlx`, `axum`) | each module is a crate; only its `pub` API is visible | The owner's table: "each module is a crate" |
| Java | ArchUnit layer rules | Spring Modulith `verify()` (module API in the base package, internals in sub-packages) | Both run as JUnit tests |
| Python | import-linter `layers` contract | import-linter `independence` and `forbidden` contracts between modules | `lint-imports` in CI |
| Kotlin (KMP, Android) | *proposal*: Konsist tests, or Gradle module dependencies (domain module without Android or Ktor dependencies) | Gradle modules with `implementation` (not `api`) dependencies | Confirm in the mobile phase |
| Swift | Swift Package targets per layer: a domain target without dependencies | targets per feature; `internal` access by default | No common lint for imports: the package graph is the check |
| Dart (Flutter) | *proposal*: packages per layer in a Melos/pub workspace, plus a custom lint rule | packages per feature | Confirm in the Flutter phase |

## What a border holds, and whom

The modules of a TypeScript service run in one process, so no static check can
hold an author who hides on purpose what the code does. The checks are for
mistakes and shortcuts, by people and by coding agents: each way around a
border that is known fails, and what is left has to look strange in a review.

An independent attempt to break a generated project showed what follows from
that:

- **A rule about imports also covers what hands things on.** The contract and
  the kernel import next to nothing and follow the lint rules of modules, and code outside `apps/`, `services/`
  and `libs/` may not be imported. Otherwise one line in them opens every border.
- **Code that a check does not read is refused**, not ignored: other file
  types, generated names, settings below the root, aliases for paths. Documents,
  snapshots and tests are free.
- **The database library checks at run time**, because types and lint cannot.
  It takes only expressions it made itself, frozen, and copies every value. It
  takes only the table objects the service lists in `src/schema.ts`, so
  declaring the table of another module again leads nowhere. The cost: a column
  has no computed default (`$defaultFn`).

The Go code of the desktop app has two borders of its own: only `main.go` imports
Wails, and only `internal/keychain/` the library for the store of the system. The
front end adds one for all apps: none imports the code of another. The desktop
app shows the screens of the web app by building them again, and its start is the
one place that names them ([0029](decisions/0029-desktop-app-with-wails.md)).

Every back-end or mobile module declares a `boundaries` check in its manifest;
a module without one is not accepted. The CI matrix runs it on every
combination, and the generated project runs it in its own CI and in
`mise run check`.

Each of these checks has a negative test in this repository: a file that
crosses the boundary on purpose and must fail, so a misconfigured rule that
passes everything is caught. For TypeScript they are in
`xtask/tests/generated/`, which breaks a generated project once per rule;
`cargo xtask combinations` runs them.
