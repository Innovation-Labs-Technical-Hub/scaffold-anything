# 0017. Shared files are merged by structure; YAML is avoided

- Status: Accepted; proven by a spike
- Date: 2026-12-23

## Context

Several modules contribute to the same files: `package.json`, `Cargo.toml`,
compose files, `README.md`, `.gitignore`.

## Decision

Each format has a merger that parses, merges and writes back with stable
ordering: JSON, TOML, Markdown by sections, line files by commented blocks.
YAML merging is not used, because the spike showed comments above inserted
entries are lost; compose files use `include:` and workflows are one file per
ecosystem.

## Consequences

- A new shared format needs a merger and tests before a module may contribute
  to it.

## See

[engine/merging.md](../engine/merging.md),
[spike](../../spikes/structural-merge/README.md).
