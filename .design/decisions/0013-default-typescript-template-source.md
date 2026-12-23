# 0013. The default TypeScript template starts from the owner's repository

- Status: Accepted (owner); open points closed by 0020 and 0022
- Date: 2026-12-23

## Context

The owner has a working TypeScript project whose tenancy and port patterns
fit this tool, but whose tools and layout differ from the approved table.

## Decision

That repository is the source of the default TypeScript template. The
approved table and layout win where they differ. Nothing is copied until the
gate passes: license statement, secret scan over history, personal data and
local paths, third-party material.

## Consequences

- The largest cost is the move from libSQL/D1 to PostgreSQL, which also
  brings row-level security as a second wall for tenants.
- The ESLint syntax bans must be re-proved in Biome or kept in a small ESLint
  config.
- Inversify or wiring by hand is open.

## See

[default-typescript-template.md](../default-typescript-template.md).
