# Template principles

Templates are modules under `modules/`. Each one is the source of part of a
generated project.

## A module is a real project

**Rule.** The files of a module are a working project of their ecosystem that
can be opened, linted, built and tested on their own, without the tool. A
project's identity (names, package paths) is written as a declared sample
identity that is valid code, and the tool replaces it through a declared
rename map. No `{{ placeholder }}` appears inside source code.

**Why.** Template text full of placeholders cannot be linted or built, so its
errors reach users first. A real project is checked by the ecosystem's own
tools every day.

**Checked by.** Each module's own checks run in CI on the module source; the
renderer fails when a sample identity survives in the output. The
comparison behind this rule is in `spikes/template-sources/`.

## Tested together or not offered

**Rule.** Every option is in at least one combination of the CI matrix, and
every pair of options that interact (share a file, a contract or a runtime) is
in at least one combination together. Each combination is generated, built,
tested, and its images built. The binary embeds this matrix and offers only
options covered by it.

**Why.** Testing every combination is exponential and unaffordable; testing
options alone misses the bugs that live between them. Declared interactions
make the matrix both small and honest.

**Checked by.** The catalog check fails when an option or an interacting pair
has no combination; a release is refused unless every combination is
green for the release commit, and so is the check on its system of every app the
tool offers (`cargo xtask release gate`).

## Versions come from the catalog

**Rule.** Every version of a tool, runtime, image or library that a module
writes is listed in `catalog/versions.toml`. A module's own files hold the same
exact version, because they are a real project; never `latest`, a range or a
floating tag. Images are pinned by digest.

**Why.** Pinned versions make generation reproducible and make CI proof
transferable. One catalog makes updates one reviewed change.

**Checked by.** `cargo xtask catalog` fails when a version in a module floats or
differs from the catalog; `cargo xtask catalog propose` proposes changes as a
diff that the matrix must prove.

## Same-language code may share, other languages stay apart

**Rule.** Code is shared only within one ecosystem, through `libs/core/*` and
`libs/utils/*`. Libraries always sit in a directory named for their ecosystem
(`libs/core/ts/...`, `libs/core/go/...`), also in a project with one language.
Cross-language agreements live in `contracts/` as schemas, never as shared
source.

**Why.** Each ecosystem has its own package manager and build graph; mixing
them in one directory breaks both.

**Checked by.** One function of the engine decides the directory; a
composition test asserts it for a project with one ecosystem.

## Back ends are modular monoliths

**Rule.** Back-end templates are modular monoliths in the DDD and SOLID style:
each module has domain, application, infrastructure and interface layers; the
domain depends on nothing outside itself; modules talk through their public
API only. Every back-end language ships with the tool that fails the build when
a boundary is crossed.

**Why.** Boundary rules that are only written down are crossed within weeks.

**Checked by.** The boundary tool of each language, listed in
`.design/boundary-enforcement.md`, runs in the module's checks and in the CI
matrix; a module without one is not accepted (review).

## Integrations go through ports

**Rule.** When the user asks for provider-agnostic integrations, each
integration is a port described once in `ports/` in the neutral schema. The
interface, the errors and the contract tests are rendered per language;
adapters are written by hand per language and provider and pass the same
contract tests.

**Why.** Hand-written interfaces per language drift apart; generated adapters
are bad code. Generate the agreement, write the implementation.

**Checked by.** Port rendering is part of the module build; every adapter's
contract test runs in the CI matrix (planned).

## Every project gets the baseline

**Rule.** Every generated project contains `README.md`, `AGENTS.md`,
`CLAUDE.md` pointing to it, skills for the four supported agents generated
from one source, `.principles/`, `.design/`, an initialised `openspec/`,
a container definition for every app and service, a development compose
file, and the answers file. Each app and service has its own `README.md` and
`AGENTS.md` that introduce it.

**Why.** A project is only usable by people and agents if it explains itself
and runs the same way everywhere.

**Checked by.** The generated-baseline spec and its tests; `cargo xtask
combinations` for every tested combination.
