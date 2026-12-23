---
name: agent-files
description: Add, change or remove a skill or the instructions coding agents follow in this repository. Use when asked to create a skill, edit AGENTS.md or CLAUDE.md, or when the check reports that agent files are out of step.
---

# Agent files

`AGENTS.md` is the only instruction file and `.agents/skills/` the only source
of skills. Claude Code reads `CLAUDE.md` and `.claude/skills/`: the first only
imports `AGENTS.md`, the second is a generated copy.

## Change an instruction

Edit `AGENTS.md`. Keep it short: what every task needs. A procedure for one
kind of task is a skill.

## Add or change a skill

1. Edit or create `.agents/skills/<name>/SKILL.md`. The name is lowercase
   letters, digits and single hyphens, and equals the directory name.
2. Start the file with front matter that has `name` and `description`. The
   description says when to use the skill; agents choose by it alone.
3. Run `mise run agents:sync`, or `npm --prefix tools run sync:agents`.
4. Run `mise run check`, or `npm --prefix tools run check`.

## Remove a skill

Delete its directory in `.agents/skills/` and in `.claude/skills/`. The sync
does not delete a skill whose source is gone, because it may be work that was
put in the wrong place.
