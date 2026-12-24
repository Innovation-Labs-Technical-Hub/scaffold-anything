# CLI architecture principles

The shape is in [`.design/engine/overview.md`](../.design/engine/overview.md).
These rules keep it from eroding.

## One engine, three ways in

**Rule.** Terminal questions, `--default` and a `scaffold.toml` file all
produce the same answers value and feed the same engine. No code path
generates files from a source other than an answers value.

**Why.** Three generators drift into three behaviors. Scripts and agents must
get exactly what a person gets.

**Checked by.** A test in a pseudo-terminal creates the same project through all
three ways and compares the trees byte for byte.

## Same answers, same version, same bytes

**Rule.** Generation is a pure function of the answers, the tool version and the
catalog embedded in that version. It reads no clock, no network, no
environment variable, no random source and no file outside its inputs. Map
iteration, file walks and merges are ordered.

**Why.** Reproducible output makes updates computable, reviews meaningful and
CI results transferable to users.

**Checked by.** `cargo xtask golden` compares every tested combination with
its stored output; a test creates one project twice and compares all bytes;
`cargo xtask boundaries` refuses clocks, environment, files and unordered maps
in engine crates. The release builds compare the project each system writes.

## Compose layers, never multiply templates

**Rule.** A project is composed from modules: base, platform, stack, feature,
provider and infrastructure. A module declares what it requires, what it
conflicts with, its questions, its files, its contributions to shared files,
its principles, its skills and its checks. No directory in the repository
holds a whole project for one combination of choices.

**Why.** Templates per combination grow as a product of the options and rot
at that speed. Modules grow as a sum.

**Checked by.** The manifest schema; the composition spec; review rejects a
module that copies another module's files.

## Shared files are merged by structure

**Rule.** Files that several modules contribute to (`package.json`,
`Cargo.toml`, `go.work`, `compose.yaml`, CI workflows, `AGENTS.md`,
`.gitignore`) are merged by a format-aware merger on parsed structure. No
module edits a shared file by text patching, line insertion or regular
expression. Two modules that set the same value differently are a composition
error, reported before any file is written.

**Why.** Text patches break on the second module that touches the same place
and fail silently. Structural merges fail loudly and early.

**Checked by.** The composition spec; the merger refuses fragments for formats
it does not know; the manifest schema has no field for text patches.

## Plan, then apply

**Rule.** Every write goes through a plan: the full list of files to create,
change or leave, computed in memory, shown to the user (or printed with
`--dry-run`), then applied. Apply stages the whole tree and moves it into place
only when everything succeeded.

**Why.** A user can only consent to what they can see, and a half-written
project is worse than none.

**Checked by.** The generation-safety spec and its tests.

## The domain does not know the terminal

**Rule.** Engine crates (catalog, manifests, questions, composition, merging, planning)
do not depend on the terminal, on clap or on prompt libraries. Only the CLI crate
talks to the user. User-facing texts live in message catalogs keyed by id,
English first, so other languages can follow without code changes.

**Why.** The engine is used by the question flow, by `--default`, by files and
by tests; terminal code in it would leak everywhere.

**Checked by.** `cargo xtask boundaries` holds each engine crate to a list of
dependencies; loading the catalog fails when a question, option or module has
no English text; a test looks up every message id the command uses.
