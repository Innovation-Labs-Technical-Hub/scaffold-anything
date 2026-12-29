---
title: Set up and run it
description: Install the packages of a new project, start it and sign up.
---

This is for the project that
[`scaffold new shop --default`](/scaffold-anything/start/first-project/) writes.
Its own `README.md` has the same steps and says more.

## With mise

[mise](https://mise.jdx.dev) installs the pinned tools. Docker with Compose, 2.24 or
newer, has to be there already. [Activate mise](https://mise.jdx.dev/getting-started.html#activate-mise)
in your shell, or `bun`, which it installs, is not found.

```sh
cd shop
mise trust
mise install
mise run setup
docker compose up --detach --wait
mise run dev
```

`mise run setup` installs the packages and writes the settings for development,
with a secret of their own, into a file that Git ignores. The containers hold
PostgreSQL and a mail server, reachable from this machine only.

Everybody who clones the project needs the lines up to `mise run setup` once.
After that, the last two start it.

## Without mise

Install the tools `mise.toml` names under `[tools]`, in the same versions. Every
name in capitals under `[env]` there is a variable: set it in each terminal you
work in. Then, in `shop`:

```sh
npm ci --prefix tools --ignore-scripts
bun install
node services/api/scripts/local-settings.mjs
docker compose up --detach --wait
bun run dev
```

`bun install` ends by saying that it blocked a postinstall. That is expected:
Bun does not run the install script of a package unless the project trusts it.

Without Docker, leave out `docker compose` and name your own PostgreSQL and mail
server in the settings of `services/api/`. See
[Service and web settings](/scaffold-anything/reference/settings/).

## Addresses

| Address | Is |
| --- | --- |
| <http://localhost:3000> | The web app |
| <http://localhost:3001> | The API |
| <http://localhost:8025> | Every mail the services sent. None leaves this machine |

## Sign up

1. Open <http://localhost:3000> and create an account.
2. Open <http://localhost:8025>, where the confirmation mail was caught.
3. Follow the link in the mail. It confirms the address and signs you in.

## Stop

Press Ctrl+C to stop the services, then:

```sh
docker compose down
```

The data stays for the next time. With `--volumes` the command also deletes the
database.

## Next

[Make the project your own](/scaffold-anything/guides/own/).
