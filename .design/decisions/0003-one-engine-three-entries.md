# 0003. Three ways in, one engine, deterministic output

- Status: Accepted (tech lead, decision 4)
- Date: 2026-12-23

## Context

Users answer in a terminal, accept defaults with `--default`, or pass a
`scaffold.toml`. Different paths that produce different results would be
three products.

## Decision

All three produce the same answers structure, validated by the same filtered
question tree, and feed one engine. The same answers and tool version produce
the same bytes. The answers and the tool version are stored in the generated
project under `.scaffold/`.

## Consequences

- Anything that varies between runs is an input: the copyright year is an
  answer, ordering never depends on hash maps, formatters are pinned.
- A golden test compares the output of the three entries byte for byte.

## See

[engine/answers-file.md](../engine/answers-file.md),
[engine/overview.md](../engine/overview.md).
