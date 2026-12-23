# 0020. TypeScript modules are wired by hand

- Status: Accepted (tech lead); closes the open point of 0013
- Date: 2026-12-23

## Context

The source of the default TypeScript template uses Inversify. The approved
table names no wiring library for TypeScript and chose wiring by hand for Go.

## Decision

Each module exports a function that takes its dependencies and returns its
public API; the service's composition root calls them. Inversify is not used.

## Consequences

- One library and its decorators less; a few more lines in the composition
  root, checked by the compiler.

## See

[default-typescript-template.md](../default-typescript-template.md).
