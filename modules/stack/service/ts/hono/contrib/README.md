## Set up

```sh
node services/sample-service/scripts/local-settings.mjs
```

The last command writes the settings for development, with a secret of their
own, into a file that Git ignores.

The services need PostgreSQL and a mail server. For development both run in
containers, reachable from this machine only:

```sh
docker compose up --detach --wait
```

Without Docker, name your own in the settings of the service, which the setup
wrote. The tests read the address of theirs from `TEST_DATABASE_URL`.

## Develop

| Address | Is |
| --- | --- |
| http://localhost:3001 | The API of `services/sample-service/` |
| http://localhost:8025 | Every mail the services sent. None leaves this machine |

## Where things are

| Path | Holds |
| --- | --- |
| `services/sample-service/` | The back end. Its [README](services/sample-service/README.md) explains the layers, the settings, and how to remove the sample modules |
