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

A new skill is a directory with a `SKILL.md`. It begins with the name of the
directory and what the skill is for:

```md
---
name: release-notes
description: Write the notes of a release. Use when somebody asks for them.
---
```

Keep long instructions in skills: the check fails when the `AGENTS.md` at the
root is larger than 32 KiB.

## Specs first

When behavior changes, the project's `AGENTS.md` asks to propose it first with
the `openspec-propose` skill. `npx --prefix tools openspec` is the command of
OpenSpec. The check of the project fails when a spec is not valid.
