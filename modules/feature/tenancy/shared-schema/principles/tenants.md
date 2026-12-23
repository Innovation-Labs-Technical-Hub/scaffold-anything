# Tenants

## Two walls stand between tenants

**Rule.** A tenant is a workspace. Every table of a module is declared with
`defineTable`, which adds `tenant_id` to its key, to what is unique, to its
indexes and to its references. The database library adds the tenant to every
statement, and policies of PostgreSQL refuse the rows of others to the role of
the service.

**Why.** One forgotten condition would show one customer the data of another.
With two walls that needs two mistakes in two places.

**Checked by.** `src/isolation.test.ts` of the service, which tries every table
from the wrong tenant, at each wall without the help of the other one. A
migration that leaves a table of tenants without a policy fails.

## The tenant comes from stored rows

**Rule.** The tenant of a request is the workspace its session is in, as long
as the user is a member of it. Both are read from the database with every
request. A module never sees a tenant and cannot name one.

**Why.** Whatever a request contains, a client can change.

**Checked by.** `src/workspaces.test.ts` of the service.

## Tables without a tenant are few

**Rule.** Only the tables about accounts and workspaces have no tenant. They
are declared in `src/identity/tables.ts` of the service, and only the code in
`src/identity/` reads them.

**Why.** They are needed to find out who asks, before there is a tenant. Both
walls leave them open.

**Checked by.** `bun run boundaries` (`module-imports-from-a-short-list`), for
modules. Review, for the service.
