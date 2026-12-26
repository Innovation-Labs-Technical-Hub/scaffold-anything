---
title: Limits of this version
description: What this early version does not do yet.
---

This is an early version. Anything can change before the first full release.

## What is not offered

<!-- generated: held-back -->

Only what is tested is offered. The choices of this version are under
[Questions and options](/scaffold-anything/reference/questions/).

## Builds are not signed

The builds are not signed or notarised. See
[Install](/scaffold-anything/start/install/).

## Projects

- A project has one service.
- Two projects cannot run at the same time on one machine: the ports of the web
  app and the mail server are fixed.
- `scaffold new` does not change the answers of a project: no platform or module
  is added later.
- `shared-schema` tenancy has no pages for workspaces and members.
- Some sets of answers have no tested lock file. The project then needs one setup
  and a commit of the lock file before its CI passes.
- Deploying to Cloudflare Workers was not tried by this repository.
