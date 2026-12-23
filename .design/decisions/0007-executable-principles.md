# 0007. Principles enforced by a tool per language

- Status: Accepted (tech lead, decision 8)
- Date: 2026-12-23

## Context

Written principles that nothing checks are ignored under pressure, by people
and by agents.

## Decision

Every principle that can be checked is checked by a tool that fails the build:
dependency-cruiser for TypeScript, depguard and `internal/` for Go, crates for
Rust, ArchUnit and Spring Modulith for Java, import-linter for Python. Each
rule has a negative fixture proving it fails.

## Consequences

- Every back-end and mobile module declares a `boundaries` check.
- Principles in `.principles/` name their check or say *(planned)*.

## See

[boundary-enforcement.md](../boundary-enforcement.md).
