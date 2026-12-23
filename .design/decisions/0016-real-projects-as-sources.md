# 0016. Template sources are real projects with a rename table

- Status: Accepted; proven by a spike
- Date: 2026-12-23

## Context

Templates with placeholders such as `{{name}}` cannot be built, linted or
tested as they are, so their errors appear only after generation.

## Decision

A module's `files/` is a real project with a fixed sample identity
(`scaffold-sample` and its spellings). The engine replaces the sample
spellings from a rename table, longest first, in contents and paths, and
fails if any sample spelling survives.

## Consequences

- The spike showed real sources passing their own tools as written, and the
  same project failing as a placeholder source (Go, Java, TypeScript tools all
  refused it) until rendered.
- An incomplete rename table is refused with the lines that still hold a
  sample spelling.

## See

[spike](../../spikes/template-sources/README.md),
[engine/module-manifest.md](../engine/module-manifest.md).
