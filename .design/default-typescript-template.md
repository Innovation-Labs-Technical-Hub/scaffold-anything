# Default TypeScript template: what comes from its source

The owner decided (2026-12-23) that the default TypeScript template starts
from one of the owner's existing repositories, called here **the source**. The
source is private to the owner; this page names only its structures. What was taken is
listed in [What was taken](#what-was-taken). Decision record:
[0013](decisions/0013-default-typescript-template-source.md).

The approved target is the [stack catalog](stack-catalog.md) and the
[generated layout](generated-layout.md). Where the source differs, the target
wins, and the cost of the change is stated here.

## The source at a glance (read on 2026-12-23)

| Area | In the source |
| --- | --- |
| Monorepo tool | Nx 24, project tags, `@nx/enforce-module-boundaries` |
| Layout | `apps/{api,web,web-e2e}`, `modules/<name>` (business modules), `packages/<name>` (shared code: kernel, database, provider contracts and adapters, UI, client core, platform, contract tests), `services/` (one Python service), `tools/` |
| Back end | Hono 5 on Bun, Inversify 8 for dependency injection, one `ContainerModule` per module |
| Database | Drizzle 0.45 with SQLite builders, libSQL locally and Cloudflare D1 deployed |
| Tenancy | A `tenantTable()` helper adds `tenant_id` to keys, unique indexes and foreign keys; a tenant-scoped database object is the only door modules get; batches instead of interactive transactions; D1 migrations that rebuild tables by copy |
| Web | React 19, Vite 8, TanStack Router and Query, Astryx (only inside the UI package) |
| Lint, checks | ESLint 10 with three custom rules (project boundaries, no Cloudflare references outside the adapter package, reference directives), `no-restricted-imports` and `no-restricted-syntax` banning `process`, `fetch`, `eval`, `globalThis`, `declare`, `namespace` and similar inside modules; boundary tests (boundaries, client boundaries, database doors, module tables) |
| TypeScript | Pinned to 6.0, because Nx could not build its project graph with TypeScript 7 |
| Agents | AGENTS.md, CLAUDE.md, a sync tool that generates agent files for four agents |
| License | No license file at the root |

## Taken, changed, left out

| Part | Decision | Reason |
| --- | --- | --- |
| Hono on Bun, Better Auth, Zod, TanStack Query, Astryx, Vitest | **Taken** | Same as the approved table (T1, T3, T4, W1, W4, T6) |
| Tenant rules: one table-declaring function, a tenant-scoped door, tenant only from session or stored row, isolation suite | **Taken**, rewritten for PostgreSQL | The best part of the source; becomes the `shared-schema` option for every language ([tenancy.md](tenancy.md)) |
| Ports with provider contracts, adapters per provider, contract tests run against every adapter | **Taken** as a pattern | Same idea as the [neutral port schema](ports-schema.md); contracts are rendered instead of hand-written |
| Boundary tests as code (database doors, module tables) | **Taken**, re-pointed | They test the source's rules, not its tools, so they survive the tool change |
| Agent files for four agents | **Taken** as an idea, replaced by this repository's mechanism | Decision 7: one mechanism for this repository and generated projects ([agent-files.md](agent-files.md)) |
| Nx | **Changed** to Turborepo + mise | H1 |
| `modules/` + `packages/` | **Changed** to `services/<name>/modules/<module>` + `libs/core/ts`, `libs/utils/ts` | Decision 1 |
| libSQL / D1 | **Changed** to PostgreSQL + Drizzle; D1 stays an alternative | T2 |
| ESLint and its custom rules | **Changed** to Biome + dependency-cruiser | T6 |
| TanStack Router on Vite | **Changed** to TanStack Start | W1 |
| Inversify | **Left out**: wiring by hand | [Decision 0020](decisions/0020-typescript-wiring-by-hand.md) |
| TypeScript 6 pin | **Left out**: use the current TypeScript | The pin existed only for Nx |
| The Python service | **Left out** of the TypeScript template | It becomes a Python back-end module in a later phase |
| Design-token and docs-sync tools, the plugin folder | **Left out** this round | Not part of a scaffold's baseline; reconsider when the web modules are built |

## Cost of each difference

### Nx → Turborepo + mise

- **Boundary checks.** The source relies on Nx tags with
  `@nx/enforce-module-boundaries`. Turborepo has no import rule. The same rule
  moves to dependency-cruiser (allowed and forbidden paths between
  `services/*/modules/*`, `libs/core/*`, `libs/utils/*`) plus package `exports`
  that expose only each package's public entry. About one day to rewrite and
  prove with negative fixtures. Gain: no dependence on Nx's project graph, so
  the TypeScript 6 pin goes away.
- **Task graph and cache.** Turborepo covers build, test and lint caching for
  the TypeScript packages. mise gives the same `dev`, `test`, `build` and
  `check` commands across languages. Low cost.

### `modules/` + `packages/` → `services/` + `libs/`

- Mechanical move: business modules go under the service that owns them
  (`services/api/modules/<name>`), shared packages under `libs/core/<eco>/` or
  `libs/utils/<eco>/`. Import paths are package names, so code changes are
  limited to workspace globs, tsconfig references and the boundary rules.
- **Tenant isolation**: none, as long as the database door moves with the
  `database` library and the rule "only modules' own tables through the
  door" is rewritten as a dependency-cruiser rule on the new paths.
- One gain: a second back-end service now has an obvious place.

### libSQL / D1 → PostgreSQL + Drizzle

This is the most expensive change.

- **Schema helpers.** `tenantTable()` is written on SQLite builders
  (`sqliteTable`, `text`, `integer`, `blob`). It must be rewritten on
  `pgTable` with PostgreSQL types (`uuid`, `timestamptz`, `jsonb`, `bytea`).
  The rule it enforces (tenant in every key, unique index and foreign key) is
  unchanged. Two to three days with tests.
- **Transactions.** The source uses batches because D1 has no interactive
  transactions. PostgreSQL has them; the tenant-scoped door gains a
  transaction method that keeps the scope. Use cases get simpler.
- **Second wall.** PostgreSQL adds row-level security. Policies are generated
  from the same table declarations and the connection sets the tenant per
  transaction (`SET LOCAL`), so a mistake in the door is still refused by the
  database. This is new work (two to three days) and a real gain for tenant
  isolation; SQLite has no equivalent.
- **Migrations.** The D1 rebuild-by-copy migrations are not needed;
  drizzle-kit's PostgreSQL migrations apply. Existing migrations are not
  carried over: the template starts with an empty history.
- **Tests.** Tests move from an in-process SQLite file to a PostgreSQL
  container (Testcontainers for Node, or the compose service). Slower; the
  isolation suite must still finish within the CI budget in
  [ci-matrix.md](ci-matrix.md).
- **Cloudflare deploy.** Workers reach PostgreSQL through Hyperdrive
  ([Two places to run](#two-places-to-run)); D1 remains the alternative for a
  Workers-only project.
  The D1 path keeps the source's SQLite helpers, so both must stay tested
  (two database modules, one door interface).

### ESLint → Biome + dependency-cruiser

- **Import boundaries** (project boundaries, Cloudflare references only in
  the adapter package, no deep imports): dependency-cruiser does these with
  path rules. Equal strength.
- **Syntax bans inside modules** (`process`, `fetch`, `eval`, `globalThis`,
  `declare`, `namespace`, reference directives): Biome has some as built-in
  rules (`noGlobalEval`, `noNamespace`), the rest need GritQL plugins. Biome's
  plugin support was checked only as far as its documentation; a spike must
  show each ban fails a fixture before ESLint is dropped. If a ban cannot be
  expressed, keep a small ESLint config for module code only. This is the main
  **boundary-check risk**: the `fetch` and `process` bans are what keep
  modules behind ports, and losing them silently would weaken the template.
- **Formatting**: Biome replaces Prettier. Low cost.

### TanStack Router → TanStack Start

- The router and query code carry over; Start adds server functions and
  server rendering. The web app's entry and build config change. Medium cost,
  no effect on tenancy or boundaries.
- The web app has no server functions of its own for data. Its server makes
  the first page and passes `/api/` on to the service, so that the browser
  knows one origin: the session cookie stays on it, no rules for other origins
  are needed, and the same API serves mobile and desktop apps later.
- Pages read through one function that checks every answer against the
  contract of the service. The contract is a TypeScript package, so no client
  is generated for the web app; other languages use the OpenAPI file.
- Astryx is beta and pinned. About half of the 376 kB (compressed) the browser
  loads first is Astryx, because its entry points import more than a page
  uses. Accepted for now; measure it again when Astryx leaves beta.
- The boundary check knows apps: features meet in pages only, and no app
  reaches the database or the inside of a service.

### Inversify → wiring by hand

The source wires modules with Inversify 8 (`@inject(Token)`, one
`ContainerModule` per module). Here each module exports a
`create<Module>(deps)` function and the service's composition root calls them:
no library, explicit, the same as the Go choice
([decision 0020](decisions/0020-typescript-wiring-by-hand.md)).

## Two places to run

Every project has both ways into production, so there is no question about it:
the files are few, and the check proves both without an account.

- **Containers.** One image for each app and service, on the pinned Bun image,
  with only the bundle and the migrations inside, owned by `root` and readable
  for the user the image runs as, whatever the permissions of the sources. The
  migrations run as a step of their own before the service starts.
- **Cloudflare Workers.** `src/worker.ts` is a second entry next to
  `src/server.ts`; everything behind it is the same code. The web app reaches
  the service through a binding, so the service needs no public address. When it
  gets one, it must not believe what a client says about its own address. The
  Worker therefore has two entrances: the public one counts by the header that
  Cloudflare sets, and the one for the web app is a named entrypoint, which only
  a binding can reach. A setting could not do this: the right value depends on
  the way in, and the one for a web app is wrong in a project without one.
- **PostgreSQL through Hyperdrive, with its cache off.** A cached answer could
  show a session after it was ended. Migrations connect to the database
  directly, because they hold a lock for the length of a session.
- **A connection for each request.** A Worker may not share a connection
  between requests. The service is made for the request and closed after its
  answer and its mails are out.
- **No Vite plugin of Cloudflare.** Version 2 no longer reads the Wrangler
  configuration. The build makes the Worker as a second server bundle, and
  `wrangler deploy --dry-run` in the check of the project proves it.
- **Wrangler, not `cf`.** Wrangler names `cf` as its successor. It is taken when
  its documentation makes it the way to go.

A dry run and the local Workers runtime do not prove an account: limits,
Hyperdrive's own behavior and mail over TLS show only on the first deploy.

## Gate before any copy

No file moves from the source into this repository until every item passes,
and the result is recorded in the copy's commit message body and in
`THIRD_PARTY_NOTICES.md` where it applies.

1. **License.** Met: the owner contributes the copied parts under this
   repository's MIT license
   ([decision 0022](decisions/0022-owner-contributes-under-mit.md)).
2. **Secrets.** A secret scanner runs over the full history of the paths to
   be copied, not only the working tree (*example*: gitleaks or trufflehog,
   pinned). Any finding blocks the copy; a real secret is also rotated.
3. **Personal data and local paths.** A search over the copied files for
   home-directory paths, e-mail addresses, personal and organization names,
   names of the owner's other projects, internal hostnames and bot or team
   names. The repository's own hygiene check (`cargo xtask check`, hygiene
   step) must pass after the copy.
4. **Third-party material.** Every file the source itself took from elsewhere
   (vendored code, fonts, icons, sample data, copied snippets) is listed with
   source and license; anything without a license that allows reuse is left
   out. Dependency licenses are checked against the allow list for generated
   projects ([licensing.md](licensing.md)).
5. **Scope.** Only the parts marked "Taken" above are copied, as a
   module of this repository ([module manifest](engine/module-manifest.md)),
   and the leftover search passes.

## What was taken

No file was copied unchanged. The target differs in the database, the
repository tool, the layout and the wiring, so the rules below were written
again for PostgreSQL and this layout, with the source open beside them.

| Structure of the source | Here |
| --- | --- |
| The function that declares tables of a tenant and refuses keys without it | `modules/library/database/`, `modules/library/tenancy/` |
| The scoped object that is the only door to the database, and errors that carry no values of a query | `modules/library/database/` |
| The structure of the isolation suite: each kind of statement, tried across tenants | `modules/feature/tenancy/` |

Result of the gate, 2026-12-23, over the paths these came from (the packages
for the kernel, the database and the contract tests of isolation):

| Item | Result |
| --- | --- |
| License | Met by [decision 0022](decisions/0022-owner-contributes-under-mit.md) |
| Secrets | gitleaks 8.30.1 over the full history of the paths (16 commits) and of the whole source (82 commits): no finding |
| Personal data and local paths | None found in the paths; the hygiene check passes on the result |
| Third-party material | None in the paths |
| Scope | Only parts marked "Taken" above |
