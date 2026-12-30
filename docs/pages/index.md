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
- A mobile app for Android and iOS: React Native with Expo. It needs the back
  end and the web app.
- A desktop app for Linux, macOS and Windows: Wails, with the screens of the web
  app. It needs the back end and the web app.
- A back end without a web app, if you choose only that.
- With no platform chosen, the baseline alone: rules, design, specs, agent
  files and checks.

**Not released yet:** the mobile and the desktop app, alone or together. The
release above refuses them. [Build from
source](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything#try-it-from-source)
for them. This also changes what the pages of the
[questions](/scaffold-anything/reference/questions/), the
[combinations](/scaffold-anything/reference/combinations/), the
[answers files](/scaffold-anything/guides/answers-file/), the
[limits](/scaffold-anything/help/limits/) and the
[versions](/scaffold-anything/reference/versions/) say.

**What was not tried:** the checks use the mobile app on an emulator of Android
and build it for iOS. The iOS app was built and never opened, and no real phone
was used. The desktop app is opened on the three systems until its screens reach
a stand-in for the web app. It was also used by hand with an account on Windows;
on Linux and macOS nobody signed in.

[Words](/scaffold-anything/reference/words/) says what the terms on these pages
mean.

For every choice and its values, see
[Questions and options](/scaffold-anything/reference/questions/). Every set of
answers that is built and checked is listed under
[Tested combinations](/scaffold-anything/reference/combinations/).

## What is offered

What is not tested is not offered.

<!-- generated: held-back -->

## What it does not do

- It does not host anything, collect telemetry, need an account or run code it
  fetches while it generates.
- It never overwrites a file you changed.

## Next

[Install `scaffold`](/scaffold-anything/start/install/), then
[create your first project](/scaffold-anything/start/first-project/).
