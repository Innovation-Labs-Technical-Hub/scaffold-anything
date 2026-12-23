# Generated layout

Every generated project has the same top level. Directories for platforms
that were not chosen are absent; everything else is always present.

```text
<project>/
  apps/                 user-facing apps: web/, desktop/, mobile/
  services/             back ends, one directory per service
  libs/
    core/               shared domain and application code
    utils/              shared technical helpers, each library with a specific name
  contracts/            cross-language agreements: OpenAPI, port schemas, events
  infra/
    docker/             compose files per module, base images
    terraform/          one directory per target (aws/, gcp/, onprem/)
  .principles/          rules of this project, from every module
  .design/              design of this project, starting with the decisions taken at generation
  openspec/             specs and changes, initialised
  .agents/skills/       skills, one source (see agent-files)
  .claude/skills/       generated copy for Claude Code
  .scaffold/            answers and file hashes
  AGENTS.md  CLAUDE.md  README.md  LICENSE  THIRD_PARTY_NOTICES.md
  compose.yaml          includes infra/docker/compose/*.yaml
  mise.toml             toolchain pins and the common dev, test, build commands
```

Each app and service has its own `README.md`, `AGENTS.md` (and `CLAUDE.md`
importing it), `Dockerfile`, and its ecosystem's manifest.

## Libraries: one ecosystem or several

Decision 1 sets the rule: with one language, libraries sit directly under
`libs/core/` and `libs/utils/`; with several, one more level names the
ecosystem. Code is shared only within an ecosystem.

The level is decided by **ecosystem**, not language: TypeScript and
JavaScript are one ecosystem (`ts`); Kotlin and Java are one (`jvm`); Swift
(`swift`) and Dart (`dart`) are their own.

### Example 1: one ecosystem

Answers (*example*): back end TypeScript with two services, web React.

```text
order-desk/
  apps/web/                     React app (package @order-desk/web)
  services/api/                 HTTP API (package @order-desk/api)
    modules/orders/             business module, its own package
    modules/billing/
  services/worker/              background jobs (package @order-desk/worker)
  libs/core/kernel/             shared domain types (package @order-desk/kernel)
  libs/core/database/           tenant-scoped data access
  libs/utils/date-format/       one helper library, named for what it does
  contracts/openapi/api.yaml
  infra/docker/compose/{api,worker,web,postgres}.yaml
  package.json                  workspaces: apps/*, services/*, services/*/modules/*, libs/*/*
  turbo.json
```

### Example 2: several ecosystems

Answers (*example*): back end Go and Python, web React, desktop Wails (Go
shell with the web stack).

```text
order-desk/
  apps/web/                     React (ts)
  apps/desktop/                 Wails: Go shell + the web app's UI package (go + ts)
  services/api/                 Go service
  services/insights/            Python service
  libs/core/ts/ui/              shared by apps/web and apps/desktop
  libs/core/go/kernel/          shared by services/api and apps/desktop
  libs/core/python/kernel/
  libs/utils/go/retry/
  contracts/openapi/api.yaml    the Go API's contract; the web client is generated from it
  contracts/ports/email.toml    the port schema the Go and Python adapters implement
  go.work                       use ./services/api ./apps/desktop ./libs/core/go/kernel ...
  package.json                  workspaces for the ts ecosystem only
  pyproject.toml                uv workspace for the python ecosystem only
```

### Example 3: native mobile

Answers (*example*): back end default, mobile native.

```text
order-desk/
  apps/mobile/ios/              Xcode project, SwiftUI, Swift Package targets per layer
  apps/mobile/android/          Gradle project, Compose, modules per layer
  services/api/                 TypeScript (default back end)
  libs/core/ts/kernel/
  libs/core/swift/              Swift packages shared by iOS targets (when needed)
  libs/core/jvm/                Kotlin libraries shared by Android modules (when needed)
  contracts/openapi/api.yaml    both mobile clients are generated from it
```

Hybrid mobile (Expo, Flutter or Kotlin Multiplatform) is one project in
`apps/mobile/`.

## Concern recorded for the owner

The default full stack (Bun back end, React web, Wails desktop) already has
two ecosystems, because Wails is Go. A project that starts with one ecosystem
and later gains a second through `scaffold add` would have to move every
library from `libs/core/<lib>` to `libs/core/<ecosystem>/<lib>`, which is the
restructuring this layout exists to avoid. Proposal: always use the ecosystem
level. Decision 1 stands until the owner decides; see
[decisions/0011-generated-layout.md](decisions/0011-generated-layout.md).
