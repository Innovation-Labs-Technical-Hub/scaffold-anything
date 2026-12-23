# 0008. Command `scaffold`; English first, texts kept apart

- Status: Accepted (tech lead, decision 10); completed by 0023
- Date: 2026-12-23

## Context

Users and contributors need one name and one language; Vietnamese is to
follow.

## Decision

The command is `scaffold`. Documentation is in English. Terminal texts are in
English and kept in one place per crate (a messages module now, a catalog
of message ids later), so a Vietnamese catalog can be added without touching
logic.

## Consequences

- The name `scaffold` is common; a different crate or package name may be
  needed for publishing (question for the owner).

## See

[distribution.md](../distribution.md).
