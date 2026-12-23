# 0024. Libraries always sit under their ecosystem

- Status: Accepted (owner, 2026-12-23); amends 0011
- Date: 2026-12-23

## Context

The first form of 0011 put libraries directly under `libs/core/` in a project with one
ecosystem and one level deeper with several. Adding a second ecosystem later
would move every library.

## Decision

`libs/core/<ecosystem>/` and `libs/utils/<ecosystem>/`, always.

## Consequences

- The rule is one function of the engine (`library_root` in the composition
  crate).

## See

[generated-layout.md](../generated-layout.md).
