## Why

The images of a project that was created or checked out with `umask 077` did
not work. A copied file keeps its permissions, and an image runs as the user
`bun`, who then could not read the migrations of the service or the files that
the web app takes from `public/`. The step that brings the database up to date
ended with `Can't find meta/_journal.json file`, and nothing started.

## What Changes

- Each Dockerfile makes what goes into the image readable for its user.
- `cargo xtask images <project>` also builds every image of the project from
  sources only their owner may read, and has its user read every file in it.

## Capabilities

### Modified Capabilities

- `typescript-deployment`: which permissions of the sources the images need.

## Impact

The Dockerfiles of the TypeScript service and the web app. The files still
belong to `root`, so the running app cannot change them.
