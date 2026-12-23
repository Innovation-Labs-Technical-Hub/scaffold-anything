# Phase 09: Distribution and Vietnamese texts

Depends on: phase 03. Status: pending.

## Context

`.design/distribution.md`; decision 10 (English first, Vietnamese to follow).

## Requirements

- Package-manager channels named in the distribution design, signed
  binaries, an update notice that never phones home without consent.
- A Vietnamese message catalog with a completeness check.

## Acceptance criteria (a person can check)

- Installing through each documented channel gives a binary whose
  `--version` matches the release.
- `SCAFFOLD_LANG=vi scaffold new` (or the chosen setting) shows every
  question in Vietnamese; the check fails when a message id lacks a
  translation.

## Risk and rollback

Risk: publishing needs accounts held by the owner. Rollback: withdraw a
channel.
