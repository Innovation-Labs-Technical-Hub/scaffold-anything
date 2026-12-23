# 0002. Nothing is offered that CI does not test

- Status: Accepted (tech lead, decision 3), with an amendment proposed
- Date: 2026-12-23

## Context

Modules interact. An option that builds alone can break next to another.
Literally testing every combination grows as the product of all option
counts and is not affordable.

## Decision

An option is offered only together with answers it has been tested with.
The catalog lists tested combinations; the question flow filters by them.
Proposed amendment, for the owner: "tested" means every pair of options that
can meet is generated and checked (pairwise coverage), every default path is
tested in full, and a release runs the full tier.

## Consequences

- Options enter the questions later than they enter the catalog table.
- The matrix has five tiers so a pull request stays fast.

## See

[ci-matrix.md](../ci-matrix.md), [engine/catalog.md](../engine/catalog.md).
