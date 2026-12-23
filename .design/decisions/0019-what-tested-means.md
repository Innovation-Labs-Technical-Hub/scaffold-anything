# 0019. What "tested" means, and stored lock files

- Status: Accepted (tech lead); amends 0002 and 0005
- Date: 2026-12-23

## Context

0002 and 0005 each carried a proposed amendment: testing every combination
literally is not affordable, and pinned manifests alone do not pin what an
install resolves.

## Decision

An option counts as tested when it is generated, built and tested end to end
in at least one combination, is together in one combination with every option
it can affect, and the defaults run as one full combination. Lock files are
stored per tested combination and written with the project. Formatters the
engine runs are pinned. Each executable rule has a fixture that breaks it.

## Consequences

- `cargo xtask matrix` computes the pairs from the manifests and fails when
  one has no combination.
- A user may pick a set of options whose pairs are all tested but which is
  not itself a stored combination. Which lock file it gets must be settled
  with the first module that adds a workspace; see
  [engine/catalog.md](../engine/catalog.md).

## See

[ci-matrix.md](../ci-matrix.md).
