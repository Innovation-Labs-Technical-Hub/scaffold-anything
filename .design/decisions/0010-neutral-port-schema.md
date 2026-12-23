# 0010. Ports described once, rendered per language

- Status: Accepted (tech lead, decision 9); proven by a spike
- Date: 2026-12-23

## Context

Integrations (email, storage, payments) must be provider-agnostic in five
back-end languages without drifting apart.

## Decision

Each port is described in a neutral TOML schema: types, errors, operations,
fixtures and contract cases. The interface, the errors and the contract tests
are rendered into each language; adapters are written by hand per language
and provider. Rendering happens when a module is built in this repository;
the generated project contains plain code and does not depend on the tool.

## Consequences

- The spike rendered an email port into TypeScript, Go, Rust, Java and
  Python; all compiled under strict settings and passed the same 8 contract
  cases, and a faulty adapter was caught.
- The schema language must stay small: new constructs are added only when a
  port needs them.

## See

[ports-schema.md](../ports-schema.md),
[spike](../../spikes/ports-email/README.md).
