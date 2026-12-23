## Why

A scaffold runs where people keep their work. The safety spec covers the main
promises; real file systems add cases it does not name: links, read-only
directories, full disks, two runs at once, a kill in the middle.

## What Changes

- Plan, staged apply and recorded state are built.
- A new project appears in one atomic step.
- Changes to an existing directory are journaled: a killed run is undone by
  the next one.
- A lock keeps two runs away from one target.
- Files with a conflict get the new version next to them, under a name that
  is still free.

## Capabilities

### Modified Capabilities

- `generation-safety`: the cases above.

## Impact

One new crate, and the write path of `scaffold new`.
