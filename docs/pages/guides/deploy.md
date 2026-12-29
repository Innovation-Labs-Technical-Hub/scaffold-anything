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

If a proxy stands in front of the web app, set `CLIENT_IP_HEADER` of the web app
to the header of that proxy. Without it, all users count as one client. For both
settings: set it only where nobody reaches the service or the web app around the
proxy, and to a header the proxy always sets itself. Otherwise a client names a
new address with each attempt, and nothing slows it down.

**Not released yet:** in the containers of Compose, the setting of the service is
in `infra/docker/compose/behind-web.vars`, which only a project with a web app
has. In a project of version 0.0.2 without a web app, the Compose file of the
service sets it, and a reverse proxy added there passes on what a client says.
Reading a file that may be missing needs Docker Compose 2.24 or newer.

Running `scaffold new` on a project again keeps a Compose file you changed, and
writes the new version beside it with the ending `.scaffold-new`. In a project
without a web app, the kept `infra/docker/compose/api.yaml` can still have the
line `CLIENT_IP_HEADER: x-client-address`: take that line out by hand. In a
project with a web app, if you had removed the line yourself, for example to
publish a port, do not take over the `behind-web.vars` entry from the new
version: it sets the header again.

Before real people use it, put HTTPS in front, because the images speak plain
HTTP, and back up the database, because the project does not.

## Cloudflare Workers

The project's `services/api/README.md` has the steps: a PostgreSQL database that
Cloudflare can reach, a Hyperdrive configuration without a cache, the secrets and
`wrangler deploy`. Deploy the service first, then the web app as
`apps/web/README.md` says, and keep that order for each new version. It needs a
Cloudflare account, and hashing a password takes more computing time than the
free plan allows.

On Workers the web app reaches the service through a binding, and the service
needs no address of its own. A service without a web app gets one with `routes`
in `wrangler.jsonc`, and then counts sign-in attempts by the address of the client
that Cloudflare gives. With a web app in a container in front of such a service,
all of its users share one count. The service takes 3 sign-ins in 10 seconds
and 3 mails to reset a password in 60 seconds from one client, so one sender
without an account can use these up again and again, and nobody can then sign in
or reset a password. No setting changes this, and they share the limits of the
other account requests in the same way. **Not released yet:** in a project of version
0.0.2, such a service believes the address a client names in `x-client-address`.

The check of the project builds both Workers without an account. This
repository does not deploy them to Cloudflare, so the steps there were not tried.
