## Why

On Windows `scaffold new "ends."` made the directory `ends`, and `con`, `a:b`
and `nul/demo` failed with errors of the system that do not say what is wrong
with the name. Windows reads these paths as other paths before the tool looks
at their names.

## What Changes

- On Windows the names of a target are checked as they were typed, and refused
  with the name and the reason.
- A path that starts with a drive letter and `:` followed by a name, with or
  without `.\` or `./` between, is refused, as it was typed, because it cannot
  be told from a name that holds `:`.

## Capabilities

### Modified Capabilities

- `generation-safety`: which names a target may have.

## Impact

Looking at a target in `scaffold-plan`, so `scaffold new` and `scaffold doctor`.
Other platforms behave as before. A directory that exists is still used
whatever it is called, unless its name ends with a dot or a space.
