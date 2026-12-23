## Why

The generated service answers one health request. A product starts with
stored data, users who sign in, and business modules that keep apart.

## What Changes

- A database library with one door for modules, migrations, and a role for
  the service that can neither change tables nor go around their rules.
- Sign-up, sign-in, e-mail confirmation and password reset with Better Auth.
- Two small sample modules, projects and tasks, with every layer, a use case
  that spans both, and tests for each layer.
- A contract package shared with apps, and an API description made from it.

## Capabilities

### New Capabilities

- `typescript-service`: what the generated back end does when it runs.

### Modified Capabilities

- `typescript-workspace`: the borders between modules and to the database.

## Impact

New modules `library.database`, `library.tenancy.none` and
`feature.tenancy.none`; `stack.service.ts.hono`; compose services for
PostgreSQL and a mail catcher; the tests of generated projects need
PostgreSQL.
