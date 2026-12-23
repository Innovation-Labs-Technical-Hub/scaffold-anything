# Spec-first principles

This repository uses [OpenSpec](https://github.com/Fission-AI/OpenSpec),
pinned in `package.json`. Current behavior is in `openspec/specs/`, one
directory per capability. Proposed changes are in `openspec/changes/`.

## No behavior without a spec

**Rule.** Observable behavior of the tool (questions, flags, files written,
refusals, messages) is specified before it is built. The truth of what the
tool does is `openspec/specs/`, not a README or a changelog.

**Why.** A feature list that can fall behind reality will. A validated spec
tied to tests cannot.

**Checked by.** `cargo xtask check` runs `openspec validate --all --strict`.
Review rejects a behavior change without a spec delta.

## One capability per spec

**Rule.** A spec describes one capability, named by what the user gets, with a
purpose, requirements using SHALL or MUST, and at least one scenario per
requirement.

**Why.** Small specs can be owned, changed and tested on their own.

**Checked by.** OpenSpec strict validation.

## Change flow

**Rule.** Behavior changes follow: proposal (`proposal.md`, `design.md` when a
technical decision is involved, `tasks.md`, spec deltas), then implementation
with tests, then archive, which merges the deltas into `openspec/specs/`.

**Why.** Reviewing a proposal is cheap; reworking code is not.

**Checked by.** OpenSpec validation of changes; review.

## Specs describe behavior, design describes how

**Rule.** Specs say what an observer sees. They do not name crates, types or
files of this repository. Technology choices and their reasons live in
`.design/`, and significant ones are decision records in
`.design/decisions/`, reversed only by a new record that supersedes them.

**Why.** Behavior outlives implementation; mixing them makes both harder to
change.

**Checked by.** Review; the decision index in
[`.design/decisions/README.md`](../.design/decisions/README.md).
