## Why

The Compose file of the service told it to take the address of a client from
`x-client-address`, in a project without a web app too. There nobody sets that
header but the client. A reverse proxy on the Compose network needs no published
port, so a client could name the address it is counted by, and guess passwords
without being slowed down.

## What Changes

- The setting is in `infra/docker/compose/behind-web.vars`, a file that only a
  project with a web app has. The Compose file of the service reads it when it
  is there, and names no address header itself.
- The web app's own `CLIENT_IP_HEADER` carries the same warning as the one of
  the service, wherever a text tells a user to set it.
- The deploy page and the README of the service say that a web app in a
  container in front of a public Worker shares one count between all its users.

## Capabilities

### Modified Capabilities

- `typescript-deployment`: where the service in the containers takes the address
  of a client from.

## Impact

The Compose files of the TypeScript service and web app. An update of a project
without a web app takes the line out of a Compose file that nobody changed; a
changed one is kept, with the new version beside it. Reading an optional file
needs Docker Compose 2.24, which the generated project needed already.
