## Set up

```sh
node services/sample-service/scripts/local-settings.mjs
```

The last command writes the settings for development, with a secret of their
own, into a file that Git ignores.

The services need PostgreSQL and a mail server. For development both run in
containers, reachable from this machine only. This needs Docker Compose 2.24 or
newer:

```sh
docker compose up --detach --wait
```

Without Docker, name your own in the settings the setup wrote into
`services/sample-service/`: `DATABASE_ADMIN_URL`, `DATABASE_URL` and `SMTP_URL`.
The tests read the address of theirs from `TEST_DATABASE_URL`.

## Develop

| Address | Is |
| --- | --- |
| http://localhost:3001 | The API of `services/sample-service/` |
| http://localhost:8025 | Every mail the services sent. None leaves this machine |

## Deploy

Every part can run in two places, from the same code: in a container, and on
Cloudflare Workers. The containers can be tried on this machine, with the
settings the setup wrote:

```sh
docker compose --profile app up --build --detach --wait
docker compose --profile app down
```

In production, give each image its settings in the environment, with values of
its own. [services/sample-service/README.md](services/sample-service/README.md)
names them, and has the steps for Cloudflare.

## Where things are

| Path | Holds |
| --- | --- |
| `services/sample-service/` | The back end. Its [README](services/sample-service/README.md) explains the layers, the settings, and how to remove the sample modules |
