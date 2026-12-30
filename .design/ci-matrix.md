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
  merge, a declared contract (`consumes = ["openapi:api"]`), or an explicit
  `interacts_with` list;
- **the defaults as one full combination** (the most used path, tested whole).

Pairwise covering arrays over the interaction graph give a set that grows
roughly with the square of the options per axis, not with their product. With
the full approved catalog this is on the order of 60 to 90 combinations;
the check of the catalog computes the pairs and names each one that no
combination holds.

Two options interact when a module of one and a module of the other share an
ecosystem, a contract or a file of values (JSON, TOML), or say so in
`interacts_with`. Modules both bring in do not count, nor does `mise.toml`,
where every module pins its tools: a clash there is found by composing. A pair
named without need costs a combination; a missed one costs a user.

## Tiers

| Tier | Runs on | Content | Budget |
| --- | --- | --- | --- |
| 1. Static | every push | composition dry run of the full cartesian product (no build), manifest and catalog checks, golden-tree tests | minutes, no network |
| 2. Module | every push, for changed modules | each changed module's own checks on its source (lint, test, boundaries) | one job per changed module |
| 3. Affected combinations | pull requests | the matrix combinations that contain a changed module: generate, install from the stored lock file, build, test, boundaries | capped; the rest goes to tier 4 |
| 4. Full matrix | nightly and before every release | every combination, plus container image builds | the release gate |
| 5. Platform-bound | nightly | iOS builds and tests on macOS runners; Android emulator tests; desktop builds on Windows and macOS | the most expensive runners, only here |

A release is cut only from a commit whose tier 4 run is green, and whose tier 5
jobs are green for every option the tool offers; the owner decided that what
proves only held-back options does not hold a release back. The binary embeds
that commit's matrix.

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

`.github/workflows/ci.yml` runs `cargo xtask check` on Linux. With it:

- `cargo xtask matrix` composes every combination the questions allow, of the
  real templates and of the fixtures (tier 1);
- `cargo xtask golden` compares the output of each tested combination with
  `golden/`;
- `cargo xtask combinations` creates each tested combination of the real
  templates, installs from its lock file and runs the checks its modules
  declare (tiers 2 and 3, small enough to run whole). Then it breaks projects
  on purpose, one rule at a time, and expects their own checks to refuse it.

A second job, `first-project`, does what a new user does: it creates the
default project, follows its README with real containers, and uses it in a
browser, first in development (`cargo xtask browser <project>`) and then from
the built images (`cargo xtask images <project>`).

A third job, `restarts`, runs on Linux, macOS and Windows, because how Bun
watches files differs between them. It creates the default project and one with
tenancy, starts each with `bun run dev` and changes a file of every library the
service uses, which must restart it (`cargo xtask restarts <project>`). It takes
a PostgreSQL server of the runner, as no container of Linux runs on all three.

`.github/workflows/platforms.yml` is tier 5. It runs every night on `main`, and
when somebody starts it; `gh workflow run platforms.yml --field
systems="linux windows"` runs only a part. It creates the combination with every
app and uses it where `cargo xtask check` does not run: the mobile app on an
emulator of Android with a flow of Maestro, its build for iOS, and the desktop app
made and opened on Linux, macOS and Windows. The project has a workflow for each
app that does the same, and a test here compares the commands of the two. A new
option that needs such a proof is `held_back` in `catalog/options.toml` until
these jobs have passed.

The iOS app is built and not opened, and no job uses a real phone.

GitHub often has no macOS runner to give. Such a job ends as cancelled or failed
without ever having run. A run cannot say "not tested": a job has no such result,
and a workflow can neither limit how long a job waits for a runner nor start it
again by itself. So the last job, `runners`, when it gets a runner itself, names
in the summary of the run each job that ended cancelled or failed without ever
having one. Either way the run stays not passed, and the gate refuses its commit
until those jobs ran (`gh run rerun <id> --failed`).

`ci.yml` runs for pushes to `main`, pull requests and every night.

A release is refused unless the newest run of `ci.yml` on the tagged commit
passed with every job, and the newest run of `platforms.yml` on it passed every
job that proves an offered option (`cargo xtask release gate <commit>`,
[decision 0030](decisions/0030-release-from-proven-commit.md)). Every option is
offered, so every job does. The gate also refuses a
commit in which a page of the documentation site, or a text of the catalog or the
command that goes into one, still says "not released yet".
The release workflow also creates the default project with each binary it builds
and compares what they wrote, byte for byte.

Selecting affected combinations arrives when the matrix is too large to run whole
(tier 3). Container images are built for the default combination only.
