## Why

In a generated project, `bun run dev` did not restart the API after a change of
a library in `libs/`, although the README said services restart when a file
changes. On Windows, the watcher of Bun watches only files below the directory
the process starts in, and the service started in its own directory. Linux and
macOS were not affected.

## What Changes

- The `dev` script of a service starts the watcher at the root of the project,
  and names the settings files of the service, which Bun would otherwise look
  for there. The migrations of that script are given the same files.
- The READMEs say what restarts.
- `cargo xtask restarts <project>` changes a file of every library a service
  uses and expects each service that uses it to run it. CI runs it on Linux, macOS and
  Windows, and a release waits for it.

## Capabilities

### Modified Capabilities

- `typescript-workspace`: what a change of a file does in development.

## Impact

The `package.json` and README of the TypeScript service module, the README and
`mise.toml` of the TypeScript ecosystem, a task of `xtask`, a job of `ci.yml`
and the jobs the release gate expects.
