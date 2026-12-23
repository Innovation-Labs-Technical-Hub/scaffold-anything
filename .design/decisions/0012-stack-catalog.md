# 0012. The approved stack catalog

- Status: Accepted (owner); completed by 0021
- Date: 2026-12-23

## Context

The tool needs one list of what it will offer, per language and platform,
with defaults.

## Decision

The owner's table, recorded in English with default, alternatives, reason and
license per row, is the target. Options enter the questions only once tested
(0002). Every entry was checked against its official source on 2026-12-23;
problems were reported, nothing was swapped.

## Consequences

- Problems found: create-t3-turbo and clean-architecture-swiftui are stale
  references; uber-go/fx has had no release for 19 months; Prisma's `latest`
  tag is a release candidate; AGPL (Grafana, Loki), BUSL (Terraform) and
  dual-license (jOOQ) notes.

## See

[stack-catalog.md](../stack-catalog.md).
