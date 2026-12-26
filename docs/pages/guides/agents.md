---
title: Work with coding agents
description: The instructions, skills and specs of a generated project.
---

A generated project carries what a coding agent needs.

| Path | Holds |
| --- | --- |
| `AGENTS.md` | The instructions, for agents and people. Each app and service has one too |
| `CLAUDE.md` | Only an import of `AGENTS.md` |
| `.agents/skills/` | The source of every skill |
| `.claude/skills/` | A generated copy for Claude Code. Do not edit it |
| `openspec/` | What the product does, as specs, and proposed changes |

## Skills have one source

Edit skills in `.agents/skills/` only, then copy them:

```sh
mise run agents:sync
```

Without mise, `npm --prefix tools run sync:agents` does the same. The check of
the project fails when the copy differs from its source.

## Specs first

When behavior changes, the project's `AGENTS.md` asks to propose it first with
the `openspec-propose` skill. `npx --prefix tools openspec` is the command of
OpenSpec. The check of the project fails when a spec is not valid.
