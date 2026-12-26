---
title: Deploy your project
description: Containers, or Cloudflare Workers, from the same code.
---

Every part of a generated project can run in a container or on Cloudflare
Workers, from the same code.

## Containers

To try the images on your machine, with the settings that the setup wrote:

```sh
docker compose --profile app up --build --detach --wait
docker compose --profile app down
```

In production, give each image its settings in the environment, with values of
its own. The image of the service also changes the tables, with
`bun dist/migrate.js`: run that once for each new version, before the service,
with `DATABASE_ADMIN_URL`.
The settings are listed under
[Service and web settings](/scaffold-anything/reference/settings/).

## Cloudflare Workers

The project's `services/api/README.md` has the steps: a PostgreSQL database that
Cloudflare can reach, a Hyperdrive configuration without a cache, the secrets and
`wrangler deploy`. Deploy the service first, then the web app as
`apps/web/README.md` says. It needs a Cloudflare account, and hashing a password
takes more computing time than the free plan allows.

The check of the project builds both Workers without an account. This
repository does not deploy them to Cloudflare, so the steps there were not tried.
