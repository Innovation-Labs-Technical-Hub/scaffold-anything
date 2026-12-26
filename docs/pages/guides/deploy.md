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
with `DATABASE_ADMIN_URL` and `DATABASE_URL`. The running service never gets the
first one.
The settings are listed under
[Service and web settings](/scaffold-anything/reference/settings/).
`WEB_ORIGIN` has to begin with `https://`.

Set `CLIENT_IP_HEADER` of the service to `x-client-address`, in which the web app
names the client. Without it the service takes all users for one client, and the
wrong passwords of one lock everybody out of the sign-in. Let only the web app
reach the service: anybody else could name any address. For a service without a
web app, set `CLIENT_IP_HEADER` only behind a proxy, to the header of that proxy.

Before real people use it, put HTTPS in front, because the images speak plain
HTTP, and back up the database, because the project does not.

## Cloudflare Workers

The project's `services/api/README.md` has the steps: a PostgreSQL database that
Cloudflare can reach, a Hyperdrive configuration without a cache, the secrets and
`wrangler deploy`. Deploy the service first, then the web app as
`apps/web/README.md` says. It needs a Cloudflare account, and hashing a password
takes more computing time than the free plan allows.

The check of the project builds both Workers without an account. This
repository does not deploy them to Cloudflare, so the steps there were not tried.
