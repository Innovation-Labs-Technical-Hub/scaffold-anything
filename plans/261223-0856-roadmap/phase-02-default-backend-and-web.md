# Phase 02: Default TypeScript back end and web

Depends on: phase 01. Status: merged. Development with real containers is
proven in CI; a sign-in from the built images there is the last open proof.

## Context

The default back end is Hono on Bun with PostgreSQL and Drizzle; the default
web is React with TanStack Start, Tailwind and Astryx; toolchain Turborepo,
Vite and mise; deploy to Cloudflare Workers. The source is the owner's
existing TypeScript repository: see `.design/default-typescript-template.md`
for what is taken, changed and left out.

## Requirements

- The copy gate passes before any file is copied (license statement, secret
  scan over history, personal data and local paths, third-party material).
- Modules: TypeScript workspace, Hono service, Better Auth, Zod with OpenAPI,
  PostgreSQL with Drizzle, `shared-schema` tenancy with row-level security,
  Vitest, Biome, dependency-cruiser, React web with TanStack Start, Tailwind,
  Astryx, TanStack Query, Form, Zustand, Playwright, Storybook, compose
  services (PostgreSQL, Mailpit), Workers deploy configuration.
- Services are wired by hand, without Inversify
  (`.design/decisions/0020-typescript-wiring-by-hand.md`).
- Biome GritQL rules prove each syntax ban of the source with a failing
  fixture, or a small ESLint config keeps them.
- Tiers 1 to 3 of the CI matrix run on pull requests.

## Acceptance criteria (a person can check)

- `scaffold new shop --default` followed by the generated README's commands
  starts the API and web app locally with `docker compose up` and the
  documented dev command; the web page signs a user in.
- The generated project's `mise run check` passes: lint, type check, unit
  tests, boundary checks, isolation suite.
- A deliberate cross-module import and a raw database import in a module each
  fail the generated project's boundary check (negative fixtures in CI).
- The tenant isolation suite fails when the tenant filter is removed from the
  data access layer, and row-level security still refuses the query.
- No sample spelling and no source-repository name appears in the output
  (leftover search and hygiene check).
- `THIRD_PARTY_NOTICES.md` of this repository records the copy and its
  license statement.

## Risk and rollback

Risk: PostgreSQL rewrite of the tenancy helpers is the largest cost; tests on
a database container slow CI. Risk: Astryx is beta and pinned. Rollback:
modules are additive; removing a module from the catalog withdraws the option.
