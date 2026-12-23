## Why

A product for several customers must never show one of them the data of
another. That is decided at the start: added later, it changes every table,
every query and every test.

## What Changes

- A second answer to the question about tenants: one schema that all tenants
  share, with two walls between them. The database library adds the tenant to
  every key, condition and row, and policies of PostgreSQL refuse the rows of
  others also when that library has a mistake.
- Workspaces: every user starts with one, and the tenant of a request is the
  workspace of the session, read from stored rows.
- A suite that tries every table from the wrong tenant, each wall without the
  help of the other one.

## Capabilities

### New Capabilities

- `typescript-tenancy`: how a generated TypeScript service keeps tenants apart.

## Impact

New modules `library.tenancy.shared-schema` and
`feature.tenancy.shared-schema`, a tested combination with a lock file, and
the design page about tenancy.
