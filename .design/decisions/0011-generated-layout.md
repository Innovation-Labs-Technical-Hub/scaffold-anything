# 0011. Layout of generated projects

- Status: Accepted (tech lead, decision 1); amendment proposed, waiting for the owner
- Date: 2026-12-23

## Context

Generated projects need one predictable layout across languages and
platforms.

## Decision

`apps/<web|desktop|mobile>`, `services/<name>`, `libs/core/*`,
`libs/utils/*`, `contracts/`, `infra/{docker,terraform}`, `.principles/`,
`.design/`, `openspec/`. One language puts libraries directly under
`libs/core` and `libs/utils`; several add an ecosystem level. Native mobile
goes in `apps/mobile/ios` and `apps/mobile/android`.

Proposed amendment: always use the ecosystem level. The default full stack
(TypeScript back end and web, Wails desktop in Go) already has two
ecosystems, and adding a language later with `scaffold add` would otherwise
move every library.

## Consequences

- If the amendment is accepted: one rule, no restructuring, one extra
  directory level for single-language projects.
- If not: `scaffold add` must plan a move of every library and every import
  path when a second ecosystem appears.

## See

[generated-layout.md](../generated-layout.md).
