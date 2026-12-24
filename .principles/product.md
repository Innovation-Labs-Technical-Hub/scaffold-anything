# Product principles

## A monorepo, every time

**Rule.** Every generated project is one monorepo with the same top-level
shape: `apps/`, `services/`, `libs/core/`, `libs/utils/`, `contracts/`,
`infra/`, `.principles/`, `.design/`, `openspec/`, whatever the user picks.
A project with one service and nothing else still has that shape.

**Why.** A user who adds a mobile app a year later must not have to restructure.
One shape also lets agents and people find things without reading a README.

**Checked by.** The generated-baseline spec and its tests; the stored output of
every tested combination in `golden/`.

## Offer only what works

**Rule.** An option appears in the questions only when the CI matrix generates a
project that contains it, builds it, runs its tests and builds its container
images. An untested option is hidden, not labelled "experimental".

**Why.** A scaffold that produces a broken project on day one costs the user
more than having no scaffold. Trust is the product.

**Checked by.** The question engine reads the tested set embedded in the binary
and filters choices by it; `cargo xtask combinations` creates every tested
combination and runs its checks. A release is refused when that is not green, or
a check on its system of an app the tool offers (`cargo xtask release gate`; see
`.design/ci-matrix.md`).

## Opinionated defaults, honest choices

**Rule.** Every question has a default that is the highest-ranked, most
widely used option we test, listed first. The user can take the default for a
whole side (back end, web, desktop, mobile) with one answer. Ranking reasons
are recorded in the catalog, not invented at run time.

**Why.** Most users want a good answer fast; the rest want to know why it was
suggested.

**Checked by.** Loading the catalog fails when an option has no rank or reason;
question-flow spec.

## Generated projects stand alone

**Rule.** A generated project does not depend on this tool at run time, at build
time or in CI. It builds with its own ecosystem's tools. The tool is needed
only to add to or update the project later, and the user may delete it.

**Why.** A scaffold that becomes a runtime dependency becomes a lock-in.

**Checked by.** `cargo xtask combinations` runs the checks of every tested
combination with a search path that has no `scaffold`.

## Never destroy the user's work

**Rule.** The tool writes only into an empty or new directory, or into a
project it generated, through a plan the user has seen. It never overwrites a
change the user made without asking, and it leaves nothing behind when it
fails.

**Why.** A user runs a scaffold on the directory that holds their work.
One lost file ends trust for good.

**Checked by.** The generation-safety spec and its tests (staged writes,
refusal on non-empty directories, conflict detection on update).

## What the tool will not do

**Rule.** It does not host anything, collect telemetry, require an account,
run code fetched at generation time, or choose "latest" versions. It does not
maintain a template per combination of choices.

**Why.** Each of these trades the user's control or the tool's reproducibility
for a convenience we do not need.

**Checked by.** [security.md](security.md) and [cli-architecture.md](cli-architecture.md) checks; review.
