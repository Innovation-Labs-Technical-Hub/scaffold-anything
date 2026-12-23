## Why

The first thing a user gets is the baseline every project shares. It must be
useful and truthful on its own, before any stack is added.

## What Changes

- The base module and one module per license are written.
- The project carries its own check of the agent files and a pinned OpenSpec,
  in a `tools/` directory with its lock file; the `scaffold` binary is not
  needed.
- Libraries always sit under their ecosystem (`libs/core/ts`).
- Directories that hold nothing yet say what belongs there.

## Capabilities

### Modified Capabilities

- `generated-baseline`: layout with `tools/` and the ecosystem level, the
  checks, what a project without services contains.

## Impact

`modules/base`, `modules/license/*`, and golden trees of their output.
