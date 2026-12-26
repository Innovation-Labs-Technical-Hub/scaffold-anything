---
title: What scaffold is
description: A command line tool that asks what you want to build and creates a monorepo for it.
---

`scaffold` is a command line tool that asks what you want to build and writes
one repository for it, with principles, design records, specs, instructions for
coding agents and checks in place. The project does not need `scaffold`
afterwards.

**Early version.** Anything can change before the first full release. This site
describes this release:

<!-- generated: release -->

## What it creates today

- A back end in TypeScript: Hono on Bun, PostgreSQL with Drizzle, sign-in with
  Better Auth.
- A web app: React with TanStack Start, Tailwind and Astryx, where a user can
  sign in.
- A back end without a web app, if you choose only that.
- With no platform chosen, the baseline alone: rules, design, specs, agent
  files and checks.

[Words](/scaffold-anything/reference/words/) says what the terms on these pages
mean.

For every choice and its values, see
[Questions and options](/scaffold-anything/reference/questions/). Every set of
answers that is built and checked is listed under
[Tested combinations](/scaffold-anything/reference/combinations/).

## What is not offered

What is not tested is not offered.

<!-- generated: held-back -->

For a new project, `scaffold new <directory> --answers <file>` that asks for one
of them ends with exit code 1 and says why.

## What it does not do

- It does not host anything, collect telemetry, need an account or run code it
  fetches while it generates.
- It never overwrites a file you changed.

## Next

[Install `scaffold`](/scaffold-anything/start/install/), then
[create your first project](/scaffold-anything/start/first-project/).
