# Roadmap

Status: proposed. Created 2026-12-23.

Phased path from the foundation to a tool that generates every stack in
the approved catalog. Each phase file has its context, requirements,
steps where useful, acceptance criteria a person can check, risk and
rollback. Every option still obeys decision 3: offered only once tested.

## Changes to the proposed order

- The engine is its own phase before the first template, built against
  fixture modules, so the default template does not shape the engine by
  accident.
- An early prerelease comes right after the default path, so the owner
  and testers can use it while other stacks are built; full distribution
  stays last.
- Other back-end languages may run in parallel with mobile and desktop
  once the default path is done: they share no files.

## Phases

| Phase | Depends on | Status |
| --- | --- | --- |
| [01. Engine and generated baseline](phase-01-engine-and-baseline.md) | none | pending |
| [02. Default TypeScript back end and web](phase-02-default-backend-and-web.md) | phase 01 | pending |
| [03. Early release for testers](phase-03-early-release.md) | phase 02 | pending |
| [04. Default mobile and desktop](phase-04-default-mobile-and-desktop.md) | phase 02 | pending |
| [05. Go, Rust, Java and Python back ends with ports and tenancy](phase-05-backend-languages.md) | phase 02 | pending |
| [06. Backend-as-a-service branch](phase-06-backend-as-a-service.md) | phase 02 | pending |
| [07. Other web frameworks, Flutter, KMP and native mobile](phase-07-more-frontends.md) | phase 04 | pending |
| [08. Terraform and production services](phase-08-infrastructure.md) | phase 05 | pending |
| [09. Distribution and Vietnamese texts](phase-09-distribution.md) | phase 03 | pending |

## Decisions needed before phases start

- Phase 2: Inversify or wiring by hand.
- Phase 3: crate or package name for publishing.
- Phase 4: always use the ecosystem level in `libs/` (decision record 0011).
- Phase 6 and 7: replacements or acceptance of the stale references.

Open questions and the reasons are in the foundation report in
[`../reports/`](../reports/).
