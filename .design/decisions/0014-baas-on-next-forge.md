# 0014. The BaaS branch is built on Next.js, modeled on next-forge

- Status: Accepted (owner)
- Date: 2026-12-23

## Context

The BaaS branch needs a proven structure for "set the keys and run".

## Decision

The branch uses Next.js and reuses next-forge's structure (one package per
provider concern, typed environment keys) and selected provider packages,
adapted to the approved defaults (Supabase, Supabase Auth). next-forge is MIT,
"Copyright (c) 2025 Vercel"; its notice travels with every derived module.

## Consequences

- next-forge's own defaults (Clerk, Prisma on Neon) are rewritten.
- The branch fixes the web framework, so the web questions are skipped.

## See

[baas-template.md](../baas-template.md).
