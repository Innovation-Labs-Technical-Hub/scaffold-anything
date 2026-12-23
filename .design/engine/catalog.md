# Catalog

The catalog is the single source of what the tool can generate and with which
versions. It lives in `catalog/` in this repository and is embedded in the
binary.

```text
catalog/
  options.toml     every option the questions can offer: id, platform, rank, reason, label ids
  versions.toml    every pinned version: tools, runtimes, libraries, images (by digest), actions (by SHA)
  matrix.toml      the tested combinations, each a full answers value
  lockfiles/       lock files produced by CI for each tested combination (see below)
```

## Options

```toml
# catalog/options.toml (example entries)
[[option]]
id = "backend.typescript.hono"
platform = "backend"
question = "backend.framework"
rank = 1                       # order in the list; 1 is the default
reason = "catalog.reason.hono" # message id: why it is suggested
modules = ["stack.service.typescript.hono"]
```

`rank` and `reason` are required. The ranking reasons come from the approved
[stack catalog](../stack-catalog.md); a reason that cites popularity cites a
dated figure.

## Versions

```toml
# catalog/versions.toml (example entries)
[npm]
hono = "5.0.5"
typescript = "7.1.2"

[images]
postgres = "postgres:18.1-alpine@sha256:<digest>"

[actions]
"actions/checkout" = "<40-character commit SHA> # v6.0.1"
```

Modules refer to keys (`catalog:hono`), never to literal versions. The render
step substitutes the pinned value into manifests (`package.json`, `go.mod`,
`Cargo.toml`, `pyproject.toml`, `build.gradle.kts`, compose files,
workflows). A module source keeps real versions in its own files so that it
stays a real project; the catalog check fails when a module's literal version
differs from the catalog value, so the two cannot drift.

## Matrix

`matrix.toml` lists the combinations CI generates, builds, tests and packages.
The question engine offers an option only when it appears in at least one
combination. How the list is chosen is in [ci-matrix.md](../ci-matrix.md).

## Lock files

Composing several modules of one ecosystem into one workspace changes the
dependency graph, so a lock file cannot be merged from module lock files. The
tool may not run a package manager at generation time
([security.md](../../.principles/security.md)). So CI produces the lock file
of each tested combination per ecosystem (`bun.lock`, `go.sum`, `Cargo.lock`,
`uv.lock`, `gradle.lockfile`), and the catalog stores it, keyed by the hash
of the combination's module set. Generation copies the matching lock file. A
combination without a stored lock file is, by definition, untested and not
offered.

## The update command

`cargo xtask catalog propose` (planned) reads each registry, finds newer
versions inside the policy (patch and minor automatically, major only on
request), writes a branch with the changed `versions.toml`, and lets CI prove
the matrix with them. Nothing reaches users until the matrix is green. A major
version bump is a reviewed change with its own notes, because it can change
generated code.

## Checks (planned, in `cargo xtask check`)

- every option has a rank, a reason and English labels;
- every option appears in the matrix; every interacting pair appears together;
- no module contains a literal version that differs from the catalog, a
  floating tag (`latest`, `^`, `~`, `*`, a branch) or an action not pinned by
  SHA;
- every matrix combination has its lock files;
- every message id referenced by the catalog exists in the English catalog.
