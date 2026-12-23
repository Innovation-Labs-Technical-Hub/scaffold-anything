## Why

The composition and catalog specs describe an engine that does not exist yet.
Building it showed cases the specs leave open: what "tested" means, how a
module is placed once per service, and which paths and names may be written.

## What Changes

- Module manifests, the catalog, rendering, merging and composition are built.
- "Tested" is defined: every option, every pair of options that can affect
  each other, and the defaults as one full combination.
- A module can be placed once per named service.
- Every output path must be valid on Linux, macOS and Windows.
- The project's display name is written only into prose, never into files a
  program parses.

## Capabilities

### Modified Capabilities

- `composition`: placement per service, portable paths, names kept as text,
  modules validated before use.
- `catalog`: the meaning of tested, unreadable version files, lock files in
  step, major versions held back by the update command.

## Impact

New engine crates, `catalog/`, `modules/`, fixture modules and two repository
tasks: `matrix` and `catalog`.
