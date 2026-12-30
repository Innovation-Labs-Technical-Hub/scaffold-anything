# web

The web app of Scaffold Sample: React with TanStack Start, Tailwind and the
components of Astryx. The server makes the first page, and the browser goes on
from there.

## Run

The app needs the API. `mise run dev`, or `bun run dev`, at the root of the
repository starts both. Here:

| Command | Does |
| --- | --- |
| `bun run dev` | Starts only the app at http://localhost:3000 |
| `bun run test` | The tests of components and functions |
| `bun run e2e` | Signs up, works and signs in with a real browser. Starts the app and the API if they do not run, and ends what it started. Needs the containers of `docker compose up` and, once, `bun run e2e:install`, which downloads the browser. Before each test it deletes the attempts the service has counted, from the PostgreSQL of those containers and from no other. So Docker has to run on this machine and be reached over a local socket, and the service has to use the database of those containers |
| `bun run stories` | Shows the components one by one at http://localhost:6006 |
| `bun run build`, `bun run start` | Builds the app, and serves what was built |

## Where things are

| Path | Holds |
| --- | --- |
| `src/routes/` | The pages. The name of a file is the address of its page; `_signed-in/` needs a session and is not part of the address |
| `src/features/<name>/` | What belongs to one subject: its queries, components and tests. `index.ts` says what the pages may use |
| `src/components/`, `src/lib/` | What several features share |
| `src/server.ts`, `src/lib/forward.ts` | Answers every request, and passes those for `/api/` on to the service, so that the browser talks to one origin only |
| `src/serve.ts`, `src/worker.ts` | What serves the built app: a process of Bun, or Cloudflare Workers |
| `src/styles/app.css` | The order of the styles, and the theme |
| `e2e/` | Tests in a browser |

## How sign-in works

The service keeps the accounts and sessions. This app shows the forms, passes
the requests on, and asks `/api/auth/get-session` who is signed in. The session
is a cookie that no script can read. Pages below `src/routes/_signed-in/` lead
to the sign-in without one; what a user may see is decided by the service, with
every request.

## Settings

| Name | Is |
| --- | --- |
| `API_ORIGIN` | Where the server of this app reaches the service. Without it, `http://127.0.0.1:3001` |
| `HOST`, `PORT` | Where the built app listens. Without them, `127.0.0.1` and 3000 |
| `CLIENT_IP_HEADER` | Behind a proxy only: the header in which it puts the address of the client |

The service gets the address of the client in `x-client-address`, so that it
counts sign-in attempts by client. In a container, set its `CLIENT_IP_HEADER` to
that name, and let only this app reach it;
`infra/docker/compose/behind-web.vars` does that for the containers of Compose.
On Cloudflare Workers, the binding in `wrangler.jsonc` leads to the entrance of
the service that reads this header.

Behind a proxy without `CLIENT_IP_HEADER` here, all clients have the address of
the proxy and are counted as one. Set it only where nobody reaches this app
around that proxy, and to a header the proxy always sets itself. Otherwise a
client names a new address with each attempt, and nothing slows it down.

## Deploy

**In a container.** `Dockerfile` makes an image. Set `API_ORIGIN`, and behind a
proxy `CLIENT_IP_HEADER`, as [Settings](#settings) says.

**On Cloudflare Workers.** `src/worker.ts` is the entry, and `wrangler.jsonc` its
configuration. Deploy the service first; its README has the steps. Then put
your domain into `wrangler.jsonc`. For each new version, deploy the service
first as well, because this app can need what only the new service has. Then:

```sh
bun run build
bun run wrangler deploy
```

The Worker reaches the service through a binding, not over the network, so
`API_ORIGIN` stays unset there.

## Add a page for a module

Add the module to the service first: its README says how. Then:

1. Export its calls from `src/lib/request.ts`, beside `projects` and `tasks`.
2. Add `src/features/<name>/`, like `src/features/projects/`. Its `index.ts` says
   what the pages may use.
3. Add its pages to `src/routes/_signed-in/`, like those of `projects`: the list
   links to the page of one entry.
4. Write a sentence in `src/lib/explain.ts` for each new reason to refuse a
   request. Without one, the page only says that it did not work.
5. Run `bun run build`, which writes the list of pages, and then
   `bun run check` at the root.

## Remove the sample

Remove the sample of the service first: its README says how.

1. Write the page that comes after the sign-in. This is
   `src/routes/_signed-in/home.tsx`, with the address `/home`:

   ```tsx
   import { Heading } from '@astryxdesign/core/Heading';
   import { createFileRoute } from '@tanstack/react-router';

   export const Route = createFileRoute('/_signed-in/home')({
     component: () => <Heading level={1}>Welcome</Heading>,
   });
   ```

2. Delete `src/features/projects/`, `src/features/tasks/` and
   `src/routes/_signed-in/projects.*`.
3. Lead to the new page: `/projects` is in `src/routes/index.tsx`, `sign-in.tsx`
   and `_signed-in.tsx`.
4. Remove the sentences about projects and tasks in `src/lib/explain.ts`, and the
   last statement of `src/lib/request.ts` with what only it uses.
5. In `e2e/sign-in.e2e.ts`, remove the steps with projects and tasks, and put
   the heading of your page in place of `Your projects`. The test about buttons
   that wait keeps `Sign out` alone.
6. Run `bun run build`, which writes the list of routes again, and then
   `bun run check` at the root. Its lint names what nobody uses any more.
