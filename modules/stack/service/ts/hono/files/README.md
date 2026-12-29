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
| `bun run dev` | Brings the database up to date and starts the service at http://localhost:3001. The service restarts when a file whose code it runs changes, its own or one of a library in `libs/`. A change of its settings file, `.env` in this directory, restarts nothing: stop `bun run dev` and start it again |
| `bun run test` | The tests. They make databases of their own on the PostgreSQL server and remove them |
| `bun run migration` | Writes a migration after a change of a `tables.ts` |
| `bun run migrate` | Applies the migrations |
| `bun run openapi` | Writes `contracts/openapi/sample-service.json` after a change of a route |

`bun run dev` starts the service from the root of the repository, because on
Windows Bun watches only files below the directory it starts in. The script
names the `.env` files of this directory that Bun reads in development, for the
migrations and for the service, so `NODE_ENV` does not change which are read.
It names `services/sample-service` too: after you copy or rename this directory,
change those paths in the `dev` script of its `package.json`.

The tests use the server in `TEST_DATABASE_URL`, with a role that may create
databases and roles; without it, the one of `docker compose`.

## Where things are

| Path | Holds |
| --- | --- |
| `contract/` | What clients may rely on: the shapes of requests and answers, and the calls that use them |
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
| `APP_ORIGINS` | The apps outside the browser that may use the service, such as `scaffold-sample://`, with commas between them. Without it, only the web app may |
| `SMTP_URL`, `MAIL_FROM` | The mail server and the sender |
| `CLIENT_IP_HEADER` | Behind a proxy only: the header in which it puts the address of the client. Cloudflare Workers do not use it |
| `HOST`, `PORT` | Where it listens. Without them, `127.0.0.1` and 3001 |

An app names itself in the header `expo-origin`, as the client of Better Auth
for apps does. This opens nothing to websites: a browser puts the website into
the header `origin`, which no page can change, and then only that one counts. For
development, `[env]` in `mise.toml` is the place for `APP_ORIGINS`: `mise run dev`
and the containers both read it there. Without mise, set it in the terminal before
`bun run dev`, or no app outside the browser can sign in.

Links in mails lead to the web app, also for a request from an app. Such a link
can carry a session, and another app on a phone could claim the same scheme.

Sign-in attempts are counted by the address of the client, not by account.
Counted by account, anybody could lock somebody else out with wrong passwords.
An attack from many addresses is therefore not slowed down here. Behind a proxy
without `CLIENT_IP_HEADER`, all clients have the address of the proxy and are
counted as one. Set it only where nobody reaches the service around that proxy,
and to a header the proxy always sets itself. Otherwise a client names a new
address with each attempt, and nothing slows it down. In the containers of a
project made with a web app, `behind-web.vars`, beside the Compose files in
`infra/docker/compose/`, sets it to `x-client-address`; without one, Compose sets
none.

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
The Worker has no address of its own. It has two entrances, which differ in what
they believe about the address of a client:

- A web app reaches it through a binding with the entrypoint `fromWebApp`, and
  names the client in `x-client-address`. No address leads to this entrance.
- For clients that reach it directly, give it an address with `routes` in
  `wrangler.jsonc`. There, only `cf-connecting-ip` counts, which Cloudflare sets
  whatever the client sent. A web app in a container comes in here too: it has no
  binding, so all of its users have the address of its server and share one
  count. The service takes 3 sign-ins in 10 seconds and 3 mails to reset a
  password in 60 seconds from one client, so one sender without an account can
  use these up again and again, and nobody can then sign in or reset a password.
  No setting changes this. They share the limits of the other account requests
  in the same way.

## Add a module

1. Copy `modules/projects/` to `modules/<name>/`, and change the name in its
   `package.json`. Name that package in the `dependencies` of the service, and
   run `bun install`.
2. Write the shapes of its requests and answers in `contract/src/<name>.ts`, with
   the calls that use them. Export the shapes from `contract/src/index.ts`, and add
   the calls to `contract/src/client.ts`. Every app uses these.
3. Write its rules, use cases and adapters. Declare its tables with `defineTable`
   in its `src/tables.ts`, under names no other table has, and export them from
   `src/schema.ts` of the service. Run `bun run migration`, and then
   `bun run migrate`: a running `mise run dev` does not apply it, and without the
   tables the new routes answer with 500.
4. Put it together in `src/modules.ts` of the service, and add its routes there.
   Run `bun run openapi`.
5. Run `bun run check` at the root.

## Remove the sample

`projects` and `tasks` show how two modules work together. To start without
them:

1. Delete `modules/projects/`, `modules/tasks/`, `contract/src/projects.ts`,
   `contract/src/tasks.ts` and every `src/sample*.test.ts`. The other tests stay:
   they are about accounts and safety.
2. Remove the lines that name the two in `package.json`, `src/schema.ts`,
   `contract/src/index.ts` and `contract/src/client.ts`. Until you have a module,
   `createClient` is `(_request: Request) => ({})`, and the test in
   `src/contract.test.ts` about a call for every route has nothing to compare:
   remove it, and write it again from the history with your first route.
3. In `src/modules.ts`, remove their imports, fields and routes. Until you have a
   module, `openModules` gives back `{ userId }`. `bun run lint` at the root names
   what nobody uses any more.
4. Run `bun install`.
5. As long as nobody uses the database, delete `migrations/` and run
   `bun run migration`, so that the history starts with your tables. The database
   for development has the old ones: empty it with
   `docker compose down --volumes` and start it again. Later, `bun run migration`
   alone writes a migration that drops the two tables.
6. Run `bun run openapi`.
7. Remove the sample from each app too, as its README says. They use the shapes
   you deleted. Then run `bun run check` at the root.
