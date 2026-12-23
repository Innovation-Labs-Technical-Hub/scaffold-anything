# Backend-as-a-service branch

The BaaS branch is for projects where a hosted provider is the back end: the
user sets the keys and runs. The owner decided (2026-12-23) that the branch is
built on Next.js and modeled on **next-forge**. Decision record:
[0014](decisions/0014-baas-on-next-forge.md). The rows it implements are B1–B6
in the [stack catalog](stack-catalog.md); the questions are in
[question-flow.md](question-flow.md), step 2.

## next-forge, as checked on 2026-12-23

- Repository `github.com/vercel/next-forge`, license file `license.md`:
  MIT, "Copyright (c) 2025 Vercel". Latest npm release 6.0.3; last commit
  2026-05-28.
- A Turborepo monorepo on Bun with Biome, the same tools as this project's
  TypeScript default.
- Apps: `app` (the signed-in product), `web` (marketing site), `api`
  (webhooks, cron), `email` (React Email previews), `docs`, `storybook`,
  `studio` (database browser).
- Packages, one per concern: `ai`, `analytics`, `auth`, `cms`,
  `collaboration`, `database`, `design-system`, `email`, `feature-flags`,
  `internationalization`, `next-config`, `notifications`, `observability`,
  `payments`, `rate-limit`, `security`, `seo`, `storage`,
  `typescript-config`, `webhooks`.
- Its own defaults differ from the approved rows: sign-in is Clerk
  (`packages/auth` depends on `@clerk/nextjs`) and the database is Prisma on
  Neon (`packages/database`). The approved defaults are Supabase for data and
  Supabase Auth for sign-in (B3, B4); Clerk is an approved alternative.

## What is reused

Reuse is of **structure and selected source files**, adapted, never a fork
that tracks upstream.

| From next-forge | Reused as | Changed |
| --- | --- | --- |
| One package per provider concern, each with its own typed environment keys (`@t3-oss/env-nextjs` with Zod) | The branch's package layout under `libs/core/` and the "set the keys and run" check: the app refuses to start and names the missing keys | Packages move from `packages/` to `libs/core/` (decision 1); package scope follows the project name |
| `packages/payments` (Stripe), `packages/email` (Resend), `packages/analytics` (PostHog), `packages/observability` (Sentry) | Provider modules for B5 and B6 | Kept close to the source; Polar added as the B5 alternative |
| `packages/auth` | Shape of the sign-in module | Rewritten for Supabase Auth as default; the Clerk version kept as the alternative |
| `packages/database` | Shape of the data module | Rewritten for Supabase (Postgres with row-level security, `supabase-js`); Prisma on Neon is not offered unless the owner adds it to the table |
| `apps/app`, `apps/web`, `apps/api` | `apps/web` (product and marketing as one Next.js app by default) and webhook routes | Split into two apps only if asked; `docs`, `storybook`, `studio` left out of the default |
| `packages/design-system` | Not reused | The project's web UI comes from the approved web rows (Tailwind with Astryx or shadcn/ui) |
| `cms`, `collaboration`, `feature-flags`, `internationalization`, `notifications`, `rate-limit`, `security`, `seo`, `storage`, `ai` | Not reused in the first version | Not in the approved table; candidates for later modules |

The B2 references (create-t3-turbo for web + Expo + Supabase; SaaS-Boilerplate
for multi-tenancy and permissions) are read for ideas only; no file is taken
from them unless a later decision says so, with its own notice.

## Notice

Every module that contains files derived from next-forge carries the notice
below, and the engine adds it to the generated project's
`THIRD_PARTY_NOTICES.md` when such a module is selected
([licensing.md](licensing.md)):

```text
Portions of this project are derived from next-forge
(https://github.com/vercel/next-forge), used under the MIT License:

Copyright (c) 2025 Vercel

Permission is hereby granted, free of charge, to any person obtaining a copy
... (full MIT text as in the next-forge license.md at the pinned commit)
```

The full text is copied from the `license.md` of the exact commit the files
were taken from, and the module's `THIRD_PARTY.md` (named by `[third_party]`
in its [manifest](engine/module-manifest.md)) records repository, commit,
paths and license. This repository's own
`THIRD_PARTY_NOTICES.md` gains the same entry in the commit that first adds
such a file.

## Gate before any copy

The same gate as for the default TypeScript template
([default-typescript-template.md](default-typescript-template.md#gate-before-any-copy)),
items 2 to 5: secret scan, personal data and local paths, third-party
material inside next-forge (fonts, images, sample content), and only the
reused parts above. Item 1 is met by next-forge's MIT license.

## Testing

The branch obeys decision 3 like every other option: the CI matrix generates
it and runs its build, lint, type check and unit tests without real keys.
Calls to providers are tested against their local emulators where one exists
(*example*: the Supabase CLI's local stack, Stripe's test mode with a mocked
HTTP server) and otherwise through the port contract tests with an in-memory
adapter. A run with real keys is a manual release check, not CI.
