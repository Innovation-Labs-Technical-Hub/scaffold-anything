# Phase 05: Go, Rust, Java and Python back ends with ports and tenancy

Depends on: phase 02. Status: pending.

## Context

Stack rows G1-G6, R1-R5, J1-J5, P1-P5 in `.design/stack-catalog.md`;
boundary tools in `.design/boundary-enforcement.md`; ports in
`.design/ports-schema.md` (proven for email in five languages by the
spike); tenancy rules in `.design/tenancy.md`.

## Requirements

- One sub-phase per language, each with: default service module, database
  and migrations, jobs, boundary checks with negative fixtures, Dockerfile,
  `shared-schema` tenancy with the same isolation suite as TypeScript.
- The port renderer moves from the spike into a crate used by `xtask` when
  modules are built; ports: email, object storage, queue (others when a
  module needs them).
- Cloudflare Containers deploy configuration for these languages.
- Alternatives (Echo, Chi, Fiber, SeaORM, Quarkus, Litestar, ...) enter only
  with their own tested combinations.

## Acceptance criteria (a person can check)

- For each language, `scaffold new` with that back end and the default web
  produces a project whose `mise run check` passes and whose web app calls
  the service.
- The same port contract cases pass in every language (CI log lists them).
- A boundary violation fixture fails in every language.
- The tenant isolation suite passes in every language and fails when its
  filter is removed.

## Risk and rollback

Risk: matrix cost grows with each language; pairwise selection keeps it
bounded. Rollback per language: withdraw its modules.
