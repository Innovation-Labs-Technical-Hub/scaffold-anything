# 0004. Never destroy, never leave a partial project

- Status: Accepted (tech lead, decision 5)
- Date: 2026-12-23

## Context

A scaffolding tool writes into users' directories. One wrong overwrite loses
work.

## Decision

The tool writes only into a new or empty directory, or into a project it
generated itself, and then only through a plan the user sees first. A file the
user changed since the tool wrote it is never overwritten. Writes are staged
and moved into place only when the whole plan succeeded.

## Consequences

- The generated project records a hash per written file in
  `.scaffold/files.toml`.
- Conflicts are reported, with the new version written next to the file for
  the user to merge.

## See

[engine/plan-and-apply.md](../engine/plan-and-apply.md).
