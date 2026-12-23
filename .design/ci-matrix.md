# CI matrix

Decision 3: an option is offered only when CI generates a combination that
contains it, builds it, runs its tests and builds its images. Testing every
combination is impossible: five back-end languages with three or four
frameworks each, seven web frameworks, four mobile paths, three desktop
shells, tenancy, ports, BaaS providers and infrastructure targets multiply
into hundreds of thousands. This page says which combinations are tested and
why that is enough.

## Why a small matrix is honest

Modules can only affect each other in three ways:

1. **Shared files**, which the composition dry run checks for conflicts on
   every possible combination without building anything (milliseconds each);
2. **Shared ecosystems**: two modules in one workspace (two TypeScript apps)
   share a lock file, a toolchain and library code;
3. **Runtime contracts**: a client and the service it calls (OpenAPI), an
   adapter and its port, a service and the compose services it needs.

Two modules that share none of these (a Go service and a Flutter app) cannot
break each other: they build in different toolchains, from different
directories, against a contract checked on its own. So the matrix needs:

- **every option at least once**, built and tested end to end;
- **every interacting pair at least once together**, where "interacting" is
  computed from the manifests: same ecosystem, a shared file with a non-trivial
  merge, a declared contract (`consumes = "openapi:api"`), or an explicit
  `interacts_with` list;
- **the defaults as one full combination** (the most used path, tested whole).

Pairwise covering arrays over the interaction graph give a set that grows
roughly with the square of the options per axis, not with their product. With
the full approved catalog this is on the order of 60 to 90 combinations;
`xtask` computes and checks it (planned: `cargo xtask matrix`).

## Tiers

| Tier | Runs on | Content | Budget |
| --- | --- | --- | --- |
| 1. Static | every push | composition dry run of the full cartesian product (no build), manifest and catalog checks, golden-tree tests | minutes, no network |
| 2. Module | every push, for changed modules | each changed module's own checks on its source (lint, test, boundaries) | one job per changed module |
| 3. Affected combinations | pull requests | the matrix combinations that contain a changed module: generate, install from the stored lock file, build, test, boundaries | capped; the rest goes to tier 4 |
| 4. Full matrix | nightly and before every release | every combination, plus container image builds | the release gate |
| 5. Platform-bound | nightly | iOS builds and tests on macOS runners; Android emulator tests; desktop builds on Windows and macOS | the most expensive runners, only here |

A release is cut only from a commit whose tier 4 and 5 runs are green; the
binary embeds that commit's matrix.

## Keeping it affordable

- **Pinned versions make caches work.** Dependency caches are keyed by the
  lock file of each combination, which changes only with the catalog.
- **Stored lock files.** Installing from a stored lock file is faster and
  repeatable; producing them is a tier 4 job that runs only when the catalog
  changes.
- **Base images.** Each ecosystem's build image is built once per catalog
  version and reused by every combination.
- **Affected only on pull requests.** The interaction graph says which
  combinations a change can reach.
- **Self-hosted runners** for tier 4 are an option the owner may take; the
  workflows do not assume them.
- **macOS minutes only nightly.** Native iOS is proven on macOS runners in
  tier 5; on Linux only its shared code and the Android side build. A
  machine without macOS cannot check the iOS app at all, so the iOS option is
  offered only after tier 5 has run for it.

## What CI does today

`.github/workflows/ci.yml` runs `cargo xtask check` on Linux. The tiers above
arrive with the first template (tiers 1 to 3) and the release phase (4 and 5).
