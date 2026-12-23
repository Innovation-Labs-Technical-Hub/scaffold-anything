# Module manifest

A module is a directory under `modules/` with a `module.toml` and the files of
a real project. The manifest is the only place a module states what it is.

## Kinds

| Kind | Example (*example*) | Adds |
| --- | --- | --- |
| `base` | `base`, `starter` | What every project has: root README, AGENTS.md, core principles, design records, `openspec/`, checks |
| `license` | `license.mit` | `LICENSE` |
| `ecosystem` | `ecosystem.ts` | The workspace of one ecosystem and its toolchain pins |
| `platform` | `platform.web` | The directory of a platform and its principles |
| `library` | `library.kernel` | A library shared inside one ecosystem |
| `stack` | `stack.service.go.gin` | One app or service of one stack, as a real project |
| `feature` | `feature.tenancy.shared-schema` | A capability added to existing stacks |
| `provider` | `provider.email.resend` | An adapter of a port for one provider |
| `infrastructure` | `infra.terraform.aws` | Containers, compose services, Terraform |

## Manifest

```toml
# modules/stack/service/go/gin/module.toml  (example)
[module]
id = "stack.service.go.gin"          # its directory, with dots
kind = "stack"
summary = "module.go-gin"            # message id
ecosystem = "go"

[placement]
# {service}, or {libs_core} and {libs_utils} for a library.
root = "services/{service}"
executable = ["scripts/dev"]         # below files/

[requires]
modules = ["ecosystem.go"]

[conflicts]
modules = []

[interaction]
# What can affect it and is not visible in shared files or requirements.
provides = ["openapi:api"]
consumes = []
interacts_with = []

[[contribute]]
file = "compose.yaml"
format = "compose-include"           # one include line; the module owns its compose file
fragment = "contrib/compose.yaml"

[[contribute]]
file = "AGENTS.md"
format = "markdown-sections"
fragment = "contrib/AGENTS.md"

[[checks]]
# Run by CI in every generated combination that contains the module.
name = "test"
run = ["go", "test", "./..."]
```

A `base` module may say `only_without = "stack"` (or `platform`,
`infrastructure`): it is part of a project only while there is no module of
that kind. `starter` uses it for what is true only
in an empty project.

An `ecosystem` module may have a `[lock]` table: see
[catalog.md](catalog.md#lock-files).

There is no field for hooks, scripts or text patches, so a module cannot ask
the engine to run anything or to edit a file by position.

## Files

```text
modules/stack/service/go/gin/
  module.toml
  files/            a real Go service: go.mod, cmd/, internal/, Dockerfile, README.md, AGENTS.md
  project/          whole files that belong at the root of the project, not at the module's place
  contrib/          fragments for shared files, each a valid file of its format
  principles/       principles this module adds to .principles/
  skills/           agent skills this module adds, one directory each
  THIRD_PARTY.md    source and license of anything taken from elsewhere
```

Only `module.toml` is required. What a directory means is fixed, so the
manifest does not list its files.

`files/` is a project that builds and tests on its own with the ecosystem's
tools ([spike](../../spikes/template-sources/README.md)). Its identity is the
sample identity `scaffold-sample`, in every spelling code uses
(`scaffold_sample`, `ScaffoldSample`, `scaffoldSample`, `SCAFFOLD_SAMPLE`,
`scaffoldsample`, and `Scaffold Sample` in text), and `sample-service` for the
name of a service. The engine replaces them, longest first, in contents and
paths, and then fails if any spelling survived, also one broken over two
lines. Spellings an ecosystem adds (a Java group, a bundle identifier) come
with its first module.

## Validation

When the sources are loaded, which `cargo xtask catalog` does for the real
templates and the fixtures:

- the id matches the directory, the kind is known, no key is unknown;
- required and refused modules exist, and nothing requires what is composed
  after it;
- every fragment parses in its format;
- no file has a `{{` placeholder;
- every principle has a rule, a reason and what checks it;
- versions are those of the catalog.

`cargo xtask golden` compares the output of every tested combination with
its stored record and checks its documents: relative links lead to files, and
commands they name exist.

To come with the first stack module: every module that writes code has a
`lint`, a `test` and a `boundaries` check, and every app or service an `image`
check.
