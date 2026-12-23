# Tenancy

The back-end question "ready for multiple tenants?" chooses how tenant data is
kept apart. It is a `feature` module per back-end stack, so it is offered for a
language only once that language's combination with it is tested.

## Options

| Option | Isolation | What is generated | Offered |
| --- | --- | --- | --- |
| `none` (default) | none | plain data access | always |
| `shared-schema` | every tenant table has a `tenant_id` in its key, unique indexes and foreign keys; the data access layer adds the tenant to every query; PostgreSQL row-level security as a second wall | tenant-scoped data access in `libs/core/<eco>/database`, a `TenantScope` taken only from the session, a two-tenant test per module, an isolation suite | first, with the default TypeScript template |
| `schema-per-tenant` | one PostgreSQL schema per tenant, chosen per connection | migrations run per schema, a tenant registry, connection routing | later, if asked |
| `database-per-tenant` | one database per tenant | not planned: an operations product more than a scaffold | no |

## Rules for `shared-schema`

These come from the default TypeScript template's source and are kept for
every language (see [default-typescript-template.md](default-typescript-template.md)):

- the tenant is taken from a stored row or the session, never from a request
  body, a message or a payload;
- module code can reach data only through the tenant-scoped access layer;
  the raw connection is not importable by modules (checked by the boundary
  tool of the language);
- every tenant table is declared through one function that adds `tenant_id`
  to the key, to every unique index and every foreign key;
- every module has a test of its use cases with two tenants on a real
  database, and an isolation suite tries every table from the wrong tenant;
- row-level security policies are generated from the same declarations, so
  a mistake in the access layer is still refused by the database.

## How TypeScript does it

- **One file decides.** `libs/core/ts/database/src/scope.ts` declares tables,
  conditions and transactions. Each answer to the question about tenants ships
  its own version of this file, so no code asks at run time whether there are
  tenants, and a project without them has no trace of it.
- **The first wall** is that file: the tenant is added to keys, unique and
  other indexes, foreign keys, conditions, joins and new rows. A module does
  not see the column.
- **The second wall** is a policy per table on `app.tenant_id`, which is set
  for one transaction. Outside of one there is no tenant, and no row. The
  policies are forced on the owner of the tables too. The service refuses to
  start with a superuser, a role that goes around policies, or an owner of
  tables: for them the second wall would not be there.
- **Workspaces** are the organizations of Better Auth. The first session of a
  user makes one with the id of the user, so that two sign-ins at once make
  one. When that id is taken, because the user founded it and was removed
  since, the next one gets a number; a sign-in never makes a member of a
  workspace that exists. Deleting a workspace is switched off, because the rows of the modules
  would stay behind.
- **Proof.** The isolation suite of the service tries every table it finds in
  `schema.ts`. The first wall is tried as a superuser, whom no policy stops,
  the second with plain statements in the role of the service.
  `xtask/tests/generated/tenancy.rs` removes each wall from a generated
  project: the suite fails for that wall, and only for that one.
- **Open:** pages for workspaces and members. The API has them.

## Relation to ports and BaaS

Tenancy is independent of provider-agnostic integrations, but adapters that
store data per tenant (object storage, email suppression lists) receive the
tenant scope through the port, never as a free string. In the BaaS branch,
tenancy is the provider's concern (row-level security in Supabase, for
example) and the question is not asked.
