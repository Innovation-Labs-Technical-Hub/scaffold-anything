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

## Add a module, remove the sample

`projects` and `tasks` in the sample show how two modules work together. The
project's own `services/api/README.md` lists the steps to add a module and to
remove the sample from the service; `apps/web/README.md` lists those for the web
app. Remove the sample of the service first.
