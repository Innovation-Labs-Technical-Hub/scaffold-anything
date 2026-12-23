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

## Relation to ports and BaaS

Tenancy is independent of provider-agnostic integrations, but adapters that
store data per tenant (object storage, email suppression lists) receive the
tenant scope through the port, never as a free string. In the BaaS branch,
tenancy is the provider's concern (row-level security in Supabase, for
example) and the question is not asked.
