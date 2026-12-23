# 0006. AGENTS.md as the only instructions; one skill source

- Status: Accepted (tech lead, decision 7), with a refinement
- Date: 2026-12-23

## Context

Four coding agents are supported: Claude Code, Codex, Antigravity, OpenCode.
Each reads instructions and skills from its own paths. Copies drift.

## Decision

AGENTS.md holds all instructions; CLAUDE.md contains only `@AGENTS.md`.
Skills live once in `.agents/skills/`. Official documentation (checked
2026-12-23) shows that Codex, Antigravity and OpenCode read `.agents/skills/`
directly, so only Claude Code needs a generated copy in `.claude/skills/`.
`cargo xtask agents sync` writes it and `cargo xtask agents check` fails on
drift. The same mechanism ships in generated projects.

## Consequences

- OpenCode also reads `.claude/skills/` and may list each skill twice; this
  is a known risk, to be checked against OpenCode's behavior.
- AGENTS.md stays under 32 KiB, Codex's default read limit.

## See

[agent-files.md](../agent-files.md).
