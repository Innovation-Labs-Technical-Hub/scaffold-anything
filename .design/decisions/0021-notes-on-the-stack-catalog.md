# 0021. Answers to the problems found in the stack catalog

- Status: Accepted (tech lead); completes 0012
- Date: 2026-12-23

## Context

Checking the approved table against official sources found licenses and stale
projects that needed a decision before their phase starts.

## Decision

- **Terraform and OpenTofu.** Generated files are validated with both tools.
- **Grafana and Loki** stay the default, as separate, unmodified services.
  The generated project names their license (AGPL-3.0).
- **Prisma** is offered only once its stable major version is the one the
  catalog pins.
- **create-t3-turbo and clean-architecture-swiftui** stay as references to
  read. No code is taken from them.

## Consequences

- The infrastructure phase needs both CLIs in CI.
- The stale references place no version or structure requirement on a
  template.

## See

[stack-catalog.md](../stack-catalog.md).
