# 0026. Packages of a TypeScript workspace are called `@repo/…`

- Status: Proposed by the implementer, 2026-12-23; for the tech lead to accept
- Date: 2026-12-23

## Context

The layout showed packages named after the project (`@order-desk/kernel`).
Their names are in every import, so the project's name decided how long those
lines are and how they sort. A fresh project with another name than the
sample's failed its own format check, and no source can be formatted for
every name at once.

## Decision

- Packages of the workspace have the fixed scope `@repo`: `@repo/kernel`,
  `@repo/api-contract`. They are private and never published, so the scope
  needs no owner in a registry. Turborepo's own templates do the same.
- The order of imports is not checked. The name of a service is still part of
  some package names, and would change the order.

## Consequences

- Renaming a project does not touch its code.
- A stored lock file differs from the project's only in the root name and the
  names of services.
- `cargo xtask combinations` checks the format of projects whose names differ
  from the sample's.
- A package that is to be published gets a scope of its own then.

## See

[generated-layout.md](../generated-layout.md).
