# 0018. OpenSpec, initialised with project-scoped skills

- Status: Accepted
- Date: 2026-12-23

## Context

Behavior is specified before it is built (`.principles/spec-first.md`).

## Decision

OpenSpec 2.4.2 is pinned in `package.json` and initialised for the shared
`.agents/skills/` location with project scope. `openspec validate --all
--strict` runs in `cargo xtask check`.

## Consequences

- `npm ci` is needed before the full check.
- OpenSpec's generated skills are third-party material (MIT) and are listed in
  the notice file.
