---
title: Limits of this version
description: What this early version does not do yet.
---

This is an early version. Anything can change before the first full release.

## What is offered

<!-- generated: held-back -->

Only what is tested is offered. The choices of this version are under
[Questions and options](/scaffold-anything/reference/questions/).

## The mobile and the desktop app

- The iOS app was built and never opened.
- No real phone was used: the mobile app ran on an emulator of Android.
- The desktop app was opened on Linux, macOS and Windows against a stand-in for
  the web app. It was used by hand with an account on Windows only: nobody signed
  in with it on Linux or macOS.
- Neither app is signed with a publisher's key, and neither was put into a store.
  The desktop app has no icon, installer or updates yet.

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
