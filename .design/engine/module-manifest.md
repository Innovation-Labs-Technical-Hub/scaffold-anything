# Module manifest

A module is a directory under `modules/` with a `module.toml` and the files of
a real project. The manifest is the only place a module states what it is.

## Kinds

| Kind | Example (*example*) | Adds |
| --- | --- | --- |
| `base` | `base` | The monorepo skeleton: root README, AGENTS.md, CLAUDE.md, `.principles/` core, `.design/`, `openspec/`, `.gitignore`, `.gitattributes`, `.editorconfig`, dev compose root |
| `platform` | `platform.web`, `platform.mobile.native` | The directory of a platform and its baseline docs and principles |
| `stack` | `stack.service.go.gin`, `stack.web.react.tanstack-start` | One app or service of one stack, as a real project |
| `feature` | `feature.tenancy.shared-schema`, `feature.auth.keycloak` | A capability added to existing stacks |
| `provider` | `provider.email.resend` | An adapter of a port for one provider |
| `infrastructure` | `infra.docker`, `infra.terraform.aws` | Containers, compose services, Terraform |

## Manifest

```toml
# modules/stack/service/go/gin/module.toml  (example)
[module]
id = "stack.service.go.gin"
kind = "stack"
summary = "module.stack-service-go-gin.summary"   # message id

[placement]
# Where the module's files land. {service} is the service name answer.
root = "services/{service}"
# The one sample identity used by every module; spellings are derived.
sample_identity = "scaffold-sample"

[requires]
modules = ["platform.backend", "ecosystem.go"]

[conflicts]
modules = []

[[questions]]
id = "backend.go.migrations"          # asked only when this module is chosen
options = ["backend.go.migrations.golang-migrate", "backend.go.migrations.goose"]

[[contribute]]
file = "compose.yaml"
format = "compose-include"            # adds one include line; the module owns its compose file
fragment = "contrib/compose-include.yaml"

[[contribute]]
file = "go.work"
format = "go-work"
fragment = "contrib/go.work"

[[contribute]]
file = "AGENTS.md"
format = "markdown-sections"
fragment = "contrib/AGENTS.md"

[principles]
files = ["principles/go-service.md"]   # copied into .principles/ of the project

[skills]
dirs = ["skills/go-service-module"]    # copied into .agents/skills/

[[checks]]
# Run by CI on the module source and on every combination containing it.
name = "lint"
run = ["golangci-lint", "run", "./..."]
[[checks]]
name = "test"
run = ["go", "test", "./..."]
[[checks]]
name = "boundaries"
run = ["golangci-lint", "run", "--enable-only", "depguard", "./..."]
[[checks]]
name = "image"
run = ["docker", "build", "-f", "Dockerfile", "."]

[third_party]
notice = "THIRD_PARTY.md"   # source and license of anything taken from elsewhere
```

There is no field for hooks, scripts or text patches, so a module cannot ask
the engine to run anything or to edit a file by position.

## Files

```text
modules/stack/service/go/gin/
  module.toml
  files/            a real Go service: go.mod, cmd/, internal/, Dockerfile, README.md, AGENTS.md
  contrib/          fragments for shared files, each a valid file of its format
  principles/       Markdown principles this module adds
  skills/           agent skills this module adds, one directory each
  THIRD_PARTY.md
```

`files/` is a project that builds and tests on its own with the ecosystem's
tools ([spike](../../spikes/template-sources/README.md)). Its identity is the
sample identity: `scaffold-sample`, `scaffold_sample`, `ScaffoldSample`,
`scaffoldsample`, `org.example.scaffoldsample`, `example.com/scaffold-sample`.
The engine derives the user's spellings from the project name and the answers
(Go module path, Java group, bundle identifier), replaces longest first in
contents and paths, then fails generation if any sample spelling survived.

## Validation (planned, in the manifest crate and `cargo xtask check`)

- the id matches the directory, the kind is known, message ids exist;
- every required module exists, no module requires one it conflicts with;
- every fragment parses in its declared format, and the format has a merger;
- `files/` contains no `{{` placeholder and no literal version that differs
  from the catalog;
- every module that writes code has at least a `lint`, a `test` and a
  `boundaries` check, and every app or service has an `image` check.
