# sample-service

The HTTP API of Scaffold Sample: Hono on Bun, PostgreSQL with Drizzle, and
sign-in with Better Auth. It is a modular monolith: one process, made of
modules that keep apart.

## Run

The database and the mail catcher run in containers; start them from the root
of the repository with `docker compose up --detach --wait`. Then, here:

| Command | Does |
| --- | --- |
| `bun run settings` | Writes `.env` for development, with a secret of its own. `mise run setup` does it too |
| `bun run dev` | Brings the database up to date and starts the service at http://localhost:3001 |
| `bun run test` | The tests. They make databases of their own on the PostgreSQL server and remove them |
| `bun run migration` | Writes a migration after a change of a `tables.ts` |
| `bun run migrate` | Applies the migrations |
| `bun run openapi` | Writes `contracts/openapi/sample-service.json` after a change of a route |

The tests use the server in `TEST_DATABASE_URL`, with a role that may create
databases and roles; without it, the one of `docker compose`.

## Where things are

| Path | Holds |
| --- | --- |
| `contract/` | What clients may rely on: the shapes of requests and answers |
| `modules/<name>/src/domain/` | The rules of the business, without any library |
| `modules/<name>/src/application/` | The use cases, and as interfaces what they need |
| `modules/<name>/src/adapters/` | HTTP routes, and the interfaces filled with the database |
| `modules/<name>/src/index.ts` | What other modules may use |
| `modules/<name>/src/module.ts`, `tables.ts` | What this service uses to put the module together |
| `src/modules.ts` | Who gets what: the only file that knows every module |
| `src/identity/` | Accounts, sessions and their mails |
| `src/service.ts` | The service as a whole |
| `src/server.ts`, `src/worker.ts` | What starts it: a process of Bun, or Cloudflare Workers |
| `migrations/` | The history of the tables. Written by `bun run migration`, never changed later |

## Settings

They come from the environment and are checked at the start, in
`src/config.ts`. `.env.example` lists those for development.

| Name | Is |
| --- | --- |
| `DATABASE_URL` | The database, with the role of the service. The service refuses to start with a role that owns tables |
| `DATABASE_ADMIN_URL` | The database, with the owner of the tables. Only `bun run migrate` reads it, and makes the other role |
| `AUTH_SECRET` | Signs the sessions: 32 random characters or more. There is no default |
| `WEB_ORIGIN` | The address of the web app. A request from another origin changes nothing |
| `SMTP_URL`, `MAIL_FROM` | The mail server and the sender |
| `CLIENT_IP_HEADER` | Behind a proxy only: the header in which it puts the address of the client. Sign-in attempts are counted by address |
| `HOST`, `PORT` | Where it listens. Without them, `127.0.0.1` and 3001 |

## Deploy

**In a container.** `Dockerfile` makes an image that serves with
`bun dist/server.js` and changes the tables with `bun dist/migrate.js`. Run the
second one first, once for each new version, with `DATABASE_ADMIN_URL`. The
running service never gets that one.

**On Cloudflare Workers.** `src/worker.ts` is the entry, and `wrangler.jsonc`
its configuration. Hashing a password takes more computing time than the free
plan allows. Once:

1. Make a PostgreSQL database that Cloudflare can reach with TLS. Bring it up
   to date with `bun run migrate` and both addresses in the environment. This
   goes to the database itself, not through Hyperdrive, which has no locks for
   a session.
2. Make a Hyperdrive configuration with the role of the service and **without a
   cache** (`--caching-disabled`): with a cache, somebody who signed out or lost
   their rights would keep them for a while.
   `bun run wrangler hyperdrive create --help` lists what it asks for. Put its id
   into `wrangler.jsonc`.
3. Put the address of the web app and the sender of the mails into
   `wrangler.jsonc`.
4. `bun run wrangler secret put AUTH_SECRET` and
   `bun run wrangler secret put SMTP_URL`. Workers cannot use port 25; take
   an address that begins with `smtps://`.
5. `bun run wrangler deploy`, which refuses while a secret is missing.

After that, `bun run migrate` and `bun run wrangler deploy` for each new version.
The Worker has no address of its own: only the web app reaches it.

## Add a module

1. Copy the layers of `modules/projects/` to `modules/<name>/`, and change the
   name in its `package.json`.
2. Declare its tables with `defineTable` in its `src/tables.ts`, and list them
   in `src/schema.ts` of the service. Run `bun run migration`.
3. Put it together in `src/modules.ts` of the service, and add its routes.
4. Name it in the `dependencies` of the service, run `bun install` and
   `bun run openapi`.

## Remove the sample

`projects` and `tasks` show how two modules work together. To start without
them:

1. Delete `modules/projects/`, `modules/tasks/`, `contract/src/projects.ts` and
   `contract/src/tasks.ts`.
2. Remove the lines that name them in `package.json`, `src/modules.ts`,
   `src/schema.ts` and `contract/src/index.ts`, and the tests in
   `src/app.test.ts` that use their routes.
3. As long as nobody uses the database, delete `migrations/` and run
   `bun run migration`, so that the history starts with your tables. Later,
   `bun run migration` alone writes a migration that drops theirs.
4. Run `bun install`, `bun run openapi` and, at the root, `bun run check`.
