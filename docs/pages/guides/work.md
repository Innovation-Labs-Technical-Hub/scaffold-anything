---
title: Work in your project
description: Develop, test and check a generated project, add a module and remove the sample.
---

This is for the project that
[`scaffold new shop --default`](/scaffold-anything/start/first-project/) writes,
after you [set it up](/scaffold-anything/start/run/). The commands run at the
root of `shop`.

## Develop

```sh
mise run dev
```

It starts the service and the web app. A service restarts when a file whose code
it runs changes. A change of its settings file restarts nothing: stop the
command and start it again.

## Test and check

```sh
mise run test
bun run format
mise run check
```

`mise run test` runs the tests, which need the containers. `bun run format`
formats the code. `mise run check` runs every check: the files for coding
agents, the specs, the lint, the boundaries, the types, the tests and the build.
CI runs the same.

The tests in a real browser are not part of it. They need the containers, and
the first command downloads the browser, once:

```sh
bun run --cwd apps/web e2e:install
bun run --cwd apps/web e2e
```

**Not released yet:** before each browser test, the attempts the service has
counted are deleted from the database of the containers. So Docker has to run on
this machine and be reached over a local socket, and the service has to use the
database of those containers.

## Change the database and the API

In `services/api/`:

```sh
bun run migration
bun run migrate
bun run openapi
```

The first writes a migration after a change of a `tables.ts`, the second applies
the migrations, the third writes `contracts/openapi/api.json` after a change of
a route.

## Add a module

`projects` and `tasks` in the sample show how two modules work together: one uses
another only through its `src/index.ts`. The project's own
`services/api/README.md` lists the steps to add one to the service. A running
`mise run dev` does not apply the new migration: run `bun run migrate` in
`services/api/`, or the new routes answer with 500.

To show the module in the web app, in `apps/web/`:

1. Export its calls from `src/lib/request.ts`, beside `projects` and `tasks`.
2. Add `src/features/<name>/`, like `src/features/projects/`. Its `index.ts` says
   what the pages may use.
3. Add its pages to `src/routes/_signed-in/`, like those of `projects`: the list
   links to the page of one entry.
4. Write a sentence in `src/lib/explain.ts` for each new reason to refuse a
   request. Without one, the page only says that it did not work.
5. Run `bun run build`, which writes the list of pages.

Then run `mise run check` at the root.

## Remove the sample

`services/api/README.md` lists the steps for the service, and
`apps/web/README.md` those for the web app. Do the service first. Commit before:
the steps delete files and the database for development. Afterwards
`scaffold new` would write the sample again.
