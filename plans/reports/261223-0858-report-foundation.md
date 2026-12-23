# Foundation report

Date: 2026-12-23. Branch `foundation`, based on `f959fb5`.

## Outcome

The foundation is in place. The rules, the design, the specs and the Cargo
workspace are committed, and three spikes back the riskiest ideas with
running code. `cargo xtask check` passes locally: hygiene, formatting,
clippy, 22 Rust tests, `cargo deny`, the agent-files check and strict OpenSpec
validation of six specs. The GitHub Actions workflow is written and linted
with actionlint, but **it has not run yet**: nothing was pushed. No
user-facing template exists, as agreed for this round.

## Done

| Deliverable | Where |
| --- | --- |
| Principles with why and how each is checked | `.principles/` (8 files; unbuilt checks marked *planned*) |
| Engine design: catalog, manifest, composition, merging, plan and apply, answers | `.design/engine/` |
| Question flow with the BaaS branch, generated layout with three examples, ports, tenancy, boundaries, agent files, CI matrix, distribution | `.design/` |
| Stack catalog: the owner's table in English, every entry checked on its official source | `.design/stack-catalog.md` |
| Default TypeScript template: taken, changed, left out, costs, copy gate | `.design/default-typescript-template.md` |
| BaaS branch on next-forge with its notice; licensing | `.design/baas-template.md`, `.design/licensing.md` |
| Decision records 0001–0018 | `.design/decisions/` |
| OpenSpec 2.4.2 initialised; specs for question flow, composition, generation safety, answers file, generated baseline, catalog | `openspec/` |
| Three spikes with code and results | `spikes/` |
| Cargo workspace: `scaffold --version` and `--help`, agent-files crate, `cargo xtask check` | `crates/`, `xtask/` |
| CI workflow (actions pinned by SHA, cargo-deny verified by checksum) | `.github/workflows/ci.yml` |
| AGENTS.md, CLAUDE.md (`@AGENTS.md`), skills in `.agents/skills/` with a generated copy for Claude Code and a drift check | root, `.agents/`, `.claude/` |
| MIT license, third-party notices, contributing guide | `LICENSE`, `THIRD_PARTY_NOTICES.md`, `CONTRIBUTING.md` |
| Roadmap in nine phases with checkable acceptance criteria | `plans/261223-0856-roadmap/` |

## Proven

- **Structural merge.** JSON, TOML, Markdown and line files from three
  modules merge into the expected bytes, the same on a second run, with
  conflicts detected; 10 tests pass. YAML loses comments above inserted
  entries, so compose files use `include:` (Docker accepted the result) and
  workflows are one file per ecosystem.
- **Real projects as sources.** Go, Java and TypeScript sources with a sample
  identity pass their own tools as written, render and pass again. The same
  sources with `{{ }}` placeholders fail at the first tool (`go.mod` usage
  error, `javac` invalid flag, npm `EINVALIDPACKAGENAME`). An incomplete
  rename table is refused, naming the lines.
- **One port, five languages.** An email port described once in TOML is
  rendered to TypeScript, Go, Rust, Java and Python. Each passes its strictest
  common check (tsc 7.1 strict, go vet, clippy pedantic, javac `-Werror`,
  mypy `--strict`) and the same eight contract cases against a hand-written
  adapter; a faulty Go adapter fails exactly the five refusal cases.
- **Agent files.** The sync and check behave as specified (10 integration
  tests), and the paths each agent reads were checked in official docs.

## Not proven

- The engine itself: composition, plan and staged apply exist only as design
  and specs.
- Determinism across machines and operating systems (only Linux was used).
- The CI workflow on GitHub's runners; Windows and macOS were not checked.
- That OpenCode handles a skill present in both `.claude/skills/` and
  `.agents/skills/` without listing it twice.
- Biome GritQL as a replacement for the source template's ESLint syntax
  bans; only Biome's documentation was read.
- The spikes are run by their own scripts, not by `cargo xtask check` or CI.
  `shellcheck` was not available, so the workflow's shell step was linted by
  actionlint only for expressions.

## Risks

- **Lock files per combination.** The tool runs no package manager while
  generating, so each tested combination needs its own stored lock files.
  Their number grows with the matrix and they must be regenerated on every
  catalog update.
- **Matrix cost.** Literal "every combination" is not affordable; the design
  uses pairwise coverage over an interaction graph (60 to 90 combinations for
  the full catalog), with macOS and device runs only nightly.
- **macOS-only iOS.** Native iOS and the iOS side of Expo and Flutter can be
  checked only on macOS runners.
- **YAML.** Any future module that must merge YAML by structure will lose
  comments; the layout avoids it today.
- **PostgreSQL rewrite of the source template's tenancy.** The largest single
  cost of the TypeScript template; it also brings row-level security.
- **Beta and stale dependencies.** Astryx is beta (0.7, pinned); two default
  references are stale (below).

## Stack catalog: problems found (nothing was swapped)

- create-t3-turbo (B2 default reference): last commit 2025-12-12, the same
  staleness given as the reason to reject nextjs/saas-starter.
- clean-architecture-swiftui (M5 default reference): last commit 2025-07-14.
- uber-go/fx (G4 alternative): no release since 2025-05.
- Prisma (T2 alternative): npm's `latest` tag is a release candidate.
- Licenses to note: Grafana and Loki (H5 default) are AGPL-3.0, fine as
  unmodified separate services; Terraform is BUSL-1.1, OpenTofu MPL-2.0; jOOQ
  is free only for open-source databases; River is MPL-2.0; golangci-lint is
  GPL-3.0 (a development tool); Convex's backend and Sentry's server are FSL.
- The Cloudflare changelog gives two dates for Containers' general
  availability (2026-04-13 and 2026-09-30); the earlier is recorded.
- Confirmed: wire, MinIO and PocketBase archived; Wails 3 stable; TanStack
  Start 1.0 in October; Astryx 0.7 beta.

## Views on decisions 1–10

1. **Layout.** Keep it, with one change: always use the ecosystem level under
   `libs/`. The default full stack is already two ecosystems (TypeScript and
   Go for Wails), and `scaffold add` would otherwise move every library when
   a second appears. Recorded as a proposal in decision record 0011.
2. **Layers with structural merge.** Keep; the spike supports it. Add: no
   YAML merging (use `include:` and one workflow per ecosystem).
3. **Nothing offered untested.** Keep the intent; define "tested" as every
   option end to end, every interacting pair together, and the defaults as one
   full combination. A literal reading is unaffordable.
4. **One engine, same bytes.** Keep. The copyright year must come from the
   answers, and formatters run by the engine must be pinned, or the bytes
   drift.
5. **Never destroy.** Keep as is.
6. **Pinned catalog.** Keep, and add stored lock files per tested
   combination; without them, "same bytes" ends at the manifest and installs
   still drift.
7. **Agent files.** Keep. Only Claude Code needs a generated copy of skills;
   the other three read `.agents/skills/` directly.
8. **Executable principles.** Keep. Each rule also needs a negative fixture
   that proves it fails, or a misconfigured check passes everything.
9. **Neutral port schema.** Keep; the spike supports it. Render when a module
   is built in this repository, so generated projects contain plain code.
10. **Name and language.** Keep. `scaffold` is a crowded name on crates.io
    and npm; a different package name may be needed for publishing.

## Questions for the owner

1. TypeScript wiring: keep Inversify, as in the source template, or wire by
   hand as the Go row does? Recommendation: by hand.
2. Publishing name for the crate and any npm wrapper, given that `scaffold`
   is likely taken.
3. Always use the ecosystem level in `libs/` (decision record 0011)?
4. Keep create-t3-turbo and clean-architecture-swiftui as default references
   despite their staleness, or name replacements?
5. Terraform or OpenTofu as the tool CI runs (the files work with both)?
6. AGPL Grafana and Loki as observability defaults, or SigNoz (MIT core)?
7. Prisma: offer only once a stable major matches what is pinned?
8. The source template has no license file: will the owner add one, or state
   in a decision record that the copied parts are contributed under MIT?
