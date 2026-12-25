## Why

On Windows `scaffold doctor` printed paths with both separators, as in
`.claude/skills\agent-files\SKILL.md`.

## What Changes

- A path inside a project is reported with `/` on every platform, as the
  project's files and records write it.

## Capabilities

### Modified Capabilities

- `project-check`: how `scaffold doctor` writes a path.

## Impact

The messages of `scaffold-agent-files`, so `scaffold doctor` and
`cargo xtask agents check`.
