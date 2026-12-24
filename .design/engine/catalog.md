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
  locks/           one lock file per tested combination and ecosystem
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

A question may be listed before it has an option. It is then never asked.

Three rules keep answers out that would not work, or that nobody has proven:

- `needs = ["backend"]` on an option of a question that takes several
  answers: it is refused without the other option of the same question.
- `fixed = true` on a question for names: it is answered with its default and
  not shown, until a combination with other names is tested.
- `held_back = "<why>"` on an option: its combinations are generated and
  checked, and nobody is offered it. A release does not wait for the workflow
  that proves it. This is for what only a system proves
  that the checks here do not run on, such as an app on macOS
  ([ci-matrix.md](../ci-matrix.md), tier 5). `cargo xtask project
  <combination> <directory>` writes such a project for
  `.github/workflows/platforms.yml`, which proves it.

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
overrides, `go.mod`, `mise.toml`, Dockerfiles, Compose files, workflows) and fails when
a version differs from the catalog, floats, or is not listed. A tool that a
workflow downloads itself is read from its variable: `MAESTRO_VERSION` is
`tool:maestro`. Nothing is
substituted at generation time. A dependency manifest of an ecosystem without
a reader is refused, so a module cannot bring versions nobody checks.

One version holds for all modules. Where a package has to exist twice, a
second pin names the module it is for, and why; `propose` leaves it to a person:

```toml
# versions.toml (example)
[[version]]
id = "npm:react"
version = "19.3.0"
license = "MIT"
only_for = "stack.mobile.ts.expo"
reason = "React Native brings a renderer that takes exactly this version."
```

A license outside the allowed list needs an `exception` that says why it is
acceptable.

## Matrix

`matrix.toml` lists the combinations that are generated and tested. An option
is offered only when it is in one of them and shares one with every option it
affects. How the list is chosen is in [ci-matrix.md](../ci-matrix.md).

## Lock files

Composing several modules of one ecosystem into one workspace changes the
dependency graph, so a lock file cannot be merged from module lock files, and
the tool may not run a package manager at generation time
([security.md](../../.principles/security.md)). There are two ways:

- A module that owns a whole workspace (`tools/`) carries its lock file.
- An ecosystem module whose workspace gets members from other modules names
  its lock file in the manifest (`[lock]`). The catalog stores one for each
  tested combination, in `catalog/locks/<combination>/`.

```toml
# modules/ecosystem/ts/module.toml
[lock]
file = "bun.lock"
without = "contrib/README-without-lock.md"   # README part of a project that has none
```

Generation looks for a stored file that **fits**: one whose list of
workspaces, with their names and dependencies, is exactly what the
`package.json` files of the project say. It is written with the project's
names. No stored file fits a set of answers that is offered and not tested as
a whole; such a project is written without one, and says so
([decision 0025](../decisions/0025-lock-file-of-an-untested-set.md)).

`cargo xtask locks update` writes the sample project of each combination
whose lock file does not fit, runs the package manager there and stores what
it wrote. `cargo xtask sample <combination> <directory>` writes a sample
project to work in.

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
- a `go.mod` requires a module that has no sum in the `go.sum` next to it;
- a manifest and its lock file disagree, or a tested combination has no
  stored lock file that fits.
