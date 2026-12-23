# Catalog

The catalog is the single source of what the tool can generate and with which
versions. It lives in `catalog/` in this repository and is embedded in the
binary.

```text
catalog/
  questions.toml   every question: stage, kind, when it is asked, defaults
  options.toml     every option: its question, rank and modules
  versions.toml    every pinned version with its license: tools, libraries, images, actions
  matrix.toml      the tested combinations, each a set of answers
  messages/en.toml the texts of questions, options and modules
```

`fixtures/catalog/` has the same files for the test modules.

## Questions and options

```toml
# questions.toml (example)
[[question]]
id = "service.framework"
stage = "stack"
kind = "one"                       # one | several | names
each = "services"                  # asked once for each service
when = ["service.language=ts"]     # all must hold; a|b for alternatives

# options.toml (example)
[[option]]
question = "service.framework"
value = "hono"
rank = 1                           # order in the list; 1 is the default
modules = ["stack.service.ts.hono"]
```

Adding a stack is adding modules, options and a combination; no code changes.
The label and the reason of every option are texts in `messages/`, and a
missing one is an error. The ranking reasons come from the approved
[stack catalog](../stack-catalog.md); a reason that cites popularity cites a
dated figure.

A question may be listed before it has an option. It is then never asked: the
`platforms` question exists today and has none.

## Versions

```toml
# versions.toml (example)
[licenses]
allow = ["MIT", "Apache-2.0"]

[[version]]
id = "npm:hono"
version = "5.0.5"
license = "MIT"

[[version]]
id = "image:grafana/grafana"
version = "13.0.2@sha256:<digest>"
license = "AGPL-3.0-only"
exception = "Runs as a separate, unmodified service."
```

A module source keeps real versions in its own files, so that it stays a real
project. The catalog check reads those files (`package.json` with its
overrides, `mise.toml`, Dockerfiles, Compose files, workflows) and fails when
a version differs from the catalog, floats, or is not listed. Nothing is
substituted at generation time. A dependency manifest of an ecosystem without
a reader is refused, so a module cannot bring versions nobody checks.

A license outside the allowed list needs an `exception` that says why it is
acceptable.

## Matrix

`matrix.toml` lists the combinations that are generated and tested. An option
is offered only when it is in one of them and shares one with every option it
affects. How the list is chosen is in [ci-matrix.md](../ci-matrix.md).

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

Built today: a module that carries a manifest carries its lock file, and the
check fails when the two disagree. That is enough while one module owns each
workspace. The stored files per combination arrive with the first module that
adds a second member to a workspace.

## The update command

`cargo xtask catalog propose` asks each registry for the stable versions, and
changes `catalog/versions.toml` where a newer one exists. It changes no other
file. Major versions are named and left alone unless `--major` is given.
Prereleases are ignored. It asks the npm registry and the release list of
Node.js, which covers what the catalog pins today, and names every pin it
cannot look up. A person then
changes the modules, and CI proves the matrix.

## Checks

`cargo xtask catalog` (part of `cargo xtask check`) loads the real templates
and the fixtures and fails when:

- a module breaks a rule of its manifest (see
  [module-manifest.md](module-manifest.md));
- an option has no rank, label or reason, or names a module that does not
  exist;
- an option is in no combination, two options that affect each other share
  none, or no combination is exactly the defaults;
- a version floats, differs from the catalog, is not listed, or its license is
  not allowed;
- a manifest and its lock file disagree.
