---
title: Change behaviour
description: Spec, scenario, test and code, and how to add an option.
---

A change of what the command does starts as an OpenSpec change.

1. Write a proposal, the change of the specs and the tasks, under
   `openspec/changes/`. Then run `cargo xtask spec`.
2. Write a failing test for each scenario. The comment before the test names it:
   `/// Scenario: <capability>: <title>`.
3. Write the code.
4. Run `cargo xtask check`.
5. Archive the change once it is merged.

The rules are in
[.principles/spec-first.md](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/.principles/spec-first.md), and the whole way of
working in [AGENTS.md](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/AGENTS.md).

## Add an option

An option is a module and catalog entries; the engine needs no new code. Add the
module under `modules/`, the option in `catalog/options.toml`, its texts in
`catalog/messages/en.toml` and a tested combination in `catalog/matrix.toml`.
An option that is in no combination is not offered, and neither is one with a
`held_back` reason, for what is not proven yet. Every version it needs goes into
`catalog/versions.toml`, with its license. After a change of a
`package.json` in `modules/`, write the lock files anew; this needs Bun and the
network:

```sh
cargo xtask locks update
```

Then accept the new output and look at the difference:

```sh
cargo xtask golden update
```

[.design/engine/catalog.md](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/.design/engine/catalog.md) describes the files.
