# Generated layout

Every generated project has the same top level. Directories for platforms
that were not chosen are absent; everything else is always present, and says
in a README what belongs in it.

```text
<project>/
  apps/                 user-facing apps: web/, desktop/, mobile/
  services/             back ends, one directory per service
  libs/
    core/<ecosystem>/   shared domain and application code
    utils/<ecosystem>/  shared technical helpers, each library with a specific name
  contracts/            cross-language agreements: OpenAPI, port schemas, events
  infra/
    docker/             compose files per module, base images
    terraform/          one directory per target (aws/, gcp/, onprem/)
  tools/                the checks of the repository itself, with their own lock file
  .principles/          rules of this project, from every module
  .design/              design of this project, starting with the decisions taken at generation
  openspec/             specs and changes, initialised
  .agents/skills/       skills, one source (see agent-files)
  .claude/skills/       generated copy for Claude Code
  .scaffold/            answers and file hashes
  AGENTS.md  CLAUDE.md  README.md  LICENSE  THIRD_PARTY_NOTICES.md
  compose.yaml          includes infra/docker/compose/*.yaml
  .github/workflows/    every check, and one for each app that uses it: in a browser, on a phone, in a window
  mise.toml             toolchain pins and the common dev, test, build commands
```

The checks in `tools/` are two Node.js scripts and the pinned OpenSpec. They
have their own directory so that a project without TypeScript has no
`package.json` at its root.

Each app and service has its own `README.md`, `AGENTS.md` (and `CLAUDE.md`
importing it), and its ecosystem's manifest. What runs on a server also has a
`Dockerfile`, and in TypeScript a `wrangler.jsonc` for Cloudflare Workers.

`docker compose up` starts what development needs, such as the database. The
profile `app` adds the images of the project itself.

Tools of a generated project send no usage data: Turborepo, Storybook,
OpenSpec, Wrangler and Better Auth are switched off in its files, where a team
that wants to send it can change that.

## Desktop app

`apps/desktop/` is a member of the TypeScript workspace and a Go module. It has no
screens: it builds those of `apps/web/` as pages that need no server
([decisions/0029-desktop-app-with-wails.md](decisions/0029-desktop-app-with-wails.md)).
While it is the only Go module there is no `go.work` and nothing in
`libs/core/go/`; both come with the second one, as in example 2.

## Libraries: always by ecosystem

Libraries sit in `libs/core/<ecosystem>/` and `libs/utils/<ecosystem>/`, also
in a project with a single language, so that adding a language later moves
nothing. Code is shared only within an ecosystem. See
[decisions/0024-ecosystem-level-in-libs.md](decisions/0024-ecosystem-level-in-libs.md).

The level is the **ecosystem**, not the language: TypeScript and JavaScript
are one (`ts`); Kotlin and Java are one (`jvm`); Swift (`swift`) and Dart
(`dart`) are their own.

### Example 1: one ecosystem

Answers (*example*): back end TypeScript with two services, web React.

```text
order-desk/
  apps/web/                     React app (package @repo/web)
  services/api/                 HTTP API (package @repo/api)
    contract/                   shapes of its requests and answers, for apps (package @repo/api-contract)
    modules/orders/             business module, its own package
    modules/billing/
  services/worker/              background jobs (package @repo/worker)
  libs/core/ts/kernel/          shared domain types (package @repo/kernel)
  libs/core/ts/database/        tenant-scoped data access
  libs/utils/ts/date-format/    one helper library, named for what it does
  contracts/openapi/api.json    written from the contract, for clients in other languages
  infra/docker/compose/{api,worker,web,postgres}.yaml
  package.json                  workspaces: apps/*, services/*, services/*/modules/*, libs/*/ts/*
  turbo.jsonc
```

### Example 2: several ecosystems

Answers (*example*): back end Go and Python, web React, desktop Wails (Go
shell with the web stack).

```text
order-desk/
  apps/web/                     React (ts)
  apps/desktop/                 Wails: Go shell + the screens of apps/web, built again (go + ts)
  services/api/                 Go service
  services/insights/            Python service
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
`apps/mobile/`. With Expo there are no `ios/` and `android/` in the repository:
Expo makes them from `app.json` for a build.
