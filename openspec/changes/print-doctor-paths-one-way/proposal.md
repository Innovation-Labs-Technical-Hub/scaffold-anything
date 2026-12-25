## Why

On Windows `scaffold doctor` still printed paths with both separators, or a
path inside the project with `\`: the directory as it was typed
(`sub/.\demo`), and files of the project named by their full path, such as a
damaged record.

## What Changes

- The directory is written one way, however it was given.
- A file or directory inside the project is named from the project directory,
  with `/`, also when an error names it.

## Capabilities

### Modified Capabilities

- `project-check`: how `scaffold doctor` writes a path in every output.

## Impact

`scaffold doctor`, and how `scaffold-agent-files` writes a path that starts
with a drive or a separator.
