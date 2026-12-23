# Phase 01: Engine and generated baseline

Depends on: none. Status: built, in review.

## Context

The engine is designed in `.design/engine/` and specified in
`openspec/specs/{composition,generation-safety,answers-file,catalog,question-flow,generated-baseline}`.
Three spikes proved structural merging, real-project sources and port
rendering. No user-facing module exists yet.

## Requirements

- The planned crates of `.design/engine/overview.md`: `scaffold-catalog`,
  `scaffold-manifest`, `scaffold-compose`, `scaffold-render` (rename tables,
  leftover search, from the template-sources spike), `scaffold-merge` (JSON,
  TOML, Markdown, line files, from the merge spike) and `scaffold-plan`
  (plan, staged apply, `.scaffold/` state); terminal questions and message
  catalogs in `scaffold-cli`. Commands: `scaffold new` (with `--default`,
  `--answers`, `--dry-run`) and `scaffold doctor`.
- A base module producing the generated baseline: README, LICENSE,
  THIRD_PARTY_NOTICES.md, `.principles/`, `.design/`, `openspec/`,
  AGENTS.md, CLAUDE.md, `.agents/skills/` with the Claude copy,
  `compose.yaml`, `mise.toml`, `.scaffold/`.
- Test fixture modules (not offered to users) to exercise merging,
  conflicts and requirements.
- `cargo xtask matrix` computes tier 1 (composition dry run of every
  combination of the fixture modules).

## Steps

1. OpenSpec change per crate group, with the existing specs as the base.
2. Port the merge spike into `scaffold-merge` with its tests.
3. Catalog and manifest parsing with validation errors that name the file.
4. Composition, then plan and staged apply, then answers in and out.
5. Terminal questions with the message catalog; `--default`; `--answers`.
6. Base module and golden tests of its output.

## Acceptance criteria (a person can check)

- `scaffold new demo --default` in an empty directory writes the baseline;
  running it twice with the same version gives identical bytes
  (`diff -r` is empty).
- The same answers given in the terminal, by `--default` and by
  `scaffold.toml` produce identical trees.
- Running `scaffold new` into a non-empty directory exits non-zero and
  changes nothing (`ls -la` before and after match).
- After editing a generated file, regenerating into the project reports a conflict, leaves
  the edit in place and writes `<name>.scaffold-new`.
- Killing the process during apply leaves the target unchanged.
- The generated project passes its own `openspec validate --all --strict`
  and agent-files check without the `scaffold` binary installed.
- `cargo xtask check` passes; every spec scenario has a test.

## Risk and rollback

Risk: the engine is designed around fixtures before a real template tests
it. Mitigation: phase 2 starts as soon as composition and apply exist, and
engine changes found there go through OpenSpec changes. Rollback: the phase
adds crates and commands; reverting its commits restores the foundation.
