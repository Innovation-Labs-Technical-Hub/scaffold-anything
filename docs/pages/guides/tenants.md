---
title: Keep customers apart
description: Tenancy in one shared schema, or none, with what each gives and costs.
---

The question "Does the product keep several customers apart?" is the question of
tenancy. Its key is `service.api.tenancy`.

| Value | What you get | What it costs |
| --- | --- | --- |
| `none` (default) | Plain data access. Every user has their own data | Nothing extra |
| `shared-schema` | Several customers in one database, kept apart twice | More rules for every table and module |

To choose it with [an answers file](/scaffold-anything/guides/answers-file/):

```toml
schema = 1
service.api.tenancy = "shared-schema"
```

## What shared-schema gives

- A workspace for every user from the first sign-in.
- A first wall in the code: the access layer adds the tenant to every query, key
  and new row, and a module does not see that column.
- A second wall in PostgreSQL: a row-level security policy on every table of
  tenants. The service refuses to start with a role that would go around it.
- A test for each module with two tenants, and a suite that tries every table
  from the wrong tenant.

The tenant is taken from a stored row or the session, never from a request.

## What it costs

Every table of tenants is declared through one function, and the database is
only reached through the access layer.

You write yourself:

- The pages to invite people, change the workspace and remove members. The API
  does all three, below `/api/auth/organization/`.
- The mail with an invitation, in `sendInvitationEmail` in
  `services/api/src/identity/access.ts`. Until then none is sent.

A project of the sample belongs to one user. The project's own `README.md` says
how to share it with the whole workspace.

Choose when you create the project: `scaffold new` does not change the answers
of a project later.
