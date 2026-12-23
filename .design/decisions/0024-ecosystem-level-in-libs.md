# 0024. Libraries always sit under their ecosystem

- Status: Proposed (recommended by the tech lead, waiting for the owner);
  would amend 0011
- Date: 2026-12-23

## Context

0011 puts libraries directly under `libs/core/` in a project with one
ecosystem and one level deeper with several. Adding a second ecosystem later
would move every library.

## Decision

`libs/core/<ecosystem>/` and `libs/utils/<ecosystem>/`, always. The engine is
built this way while the owner decides.

## Consequences

- The rule is one function of the engine (`library_root` in the composition
  crate). If the owner decides against it, that function changes, together
  with the two library READMEs of the base module.

## See

[generated-layout.md](../generated-layout.md).
