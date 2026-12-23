# 0011. Layout of generated projects

- Status: Accepted (tech lead, decision 1; ecosystem level: owner, see 0024)
- Date: 2026-12-23

## Context

Generated projects need one predictable layout across languages and
platforms.

## Decision

`apps/<web|desktop|mobile>`, `services/<name>`, `libs/core/*`,
`libs/utils/*`, `contracts/`, `infra/{docker,terraform}`, `.principles/`,
`.design/`, `openspec/`. Libraries always sit one level deeper, in a
directory named for their ecosystem (`libs/core/ts`, `libs/core/go`), also in
a project with one language. Native mobile goes in `apps/mobile/ios` and
`apps/mobile/android`.

The first form of this record left that level out while a project had one
language. The default full stack (TypeScript back end and web, Wails desktop
in Go) already has two ecosystems, and adding a language later with `scaffold
add` would have moved every library.

## Consequences

- One rule, no restructuring when a language is added, one extra directory
  level for single-language projects.

## See

[generated-layout.md](../generated-layout.md).
