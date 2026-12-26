---
title: Service and web settings
description: The environment variables of a generated project.
---

These are the settings of the project that
[`scaffold new shop --default`](/scaffold-anything/start/first-project/) writes.

## Service

Commands and paths in this table are relative to `services/api/` of the project.
The `README.md` there says more about the settings.

<!-- generated: service-settings -->

In a container behind the web app, set `CLIENT_IP_HEADER` to `x-client-address`,
also without a proxy: see
[Deploy your project](/scaffold-anything/guides/deploy/#containers).

## Web app

The `README.md` in `apps/web/` of the project says more about these.

<!-- generated: web-settings -->
