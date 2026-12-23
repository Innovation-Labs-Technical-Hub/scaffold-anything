# Phase 03: Early release for testers

Depends on: phase 02. Status: pending.

## Context

Distribution is designed in `.design/distribution.md`. Moving a minimal
release here (instead of last) lets the owner and testers use the default
path while other stacks are built.

## Requirements

- Release workflow builds binaries for Linux, macOS and Windows on tag, with
  checksums and build provenance; marked as prerelease.
- The crate or package name for publishing is decided by the owner.
- Tiers 4 and 5 of the matrix exist for the default combination.

## Acceptance criteria (a person can check)

- A tester downloads the archive for their platform, verifies its checksum
  with the documented command and runs `scaffold --version`.
- The release page lists the tested combinations embedded in the binary.
- A release cannot be created from a commit whose full matrix is not green
  (the workflow refuses).

## Risk and rollback

Risk: signing and notarization on macOS and Windows need accounts the owner
must provide. Rollback: delete the prerelease; nothing else depends on it.
