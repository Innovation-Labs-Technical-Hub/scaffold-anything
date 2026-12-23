# Engineering principles

## Tests are committed with the behavior

**Rule.** Every requirement scenario in `openspec/specs/` has an automated test,
committed with the change that introduces the behavior. A bug fix comes with a
test that fails without it. Tests call real code; doubles are used only at
process boundaries (terminal, network, clock) and never for the unit under
test.

**Why.** Specs promise behavior; tests keep the promise.

**Checked by.** `cargo xtask check` runs all tests; `cargo xtask scenarios` fails
when a scenario of `openspec/specs/` has no test that names it
(`/// Scenario: <capability>: <title>`), or a test names one that is gone.

## Golden trees for generation

**Rule.** Generation is tested by comparing the generated tree with a
committed record of it (paths, modes, contents) for every tested combination.
Expected trees are updated only by an explicit command whose diff is reviewed.

**Why.** A scaffold's output is its behavior. Reviewing the output diff is
how a reviewer sees what a change does to users.

**Checked by.** `cargo xtask golden`; `cargo xtask golden update` writes
`golden/` anew.

## Small units with names that say what they hold

**Rule.** A hand-written source file is at most 400 lines and a doc at most
800. A crate has one reason to change. `utils`, `helpers`, `common`, `misc`
and `manager` are not names for a module in this repository. (Generated
projects have `libs/utils/` because the owner asked for it; there each library
under it still has a specific name.)

**Why.** Large vague units are where logic gets duplicated and lost.

**Checked by.** `cargo xtask check` (repository hygiene step) fails on oversized
files and banned names.

## No debt ratchets

**Rule.** No baseline files, allowlists that "may only shrink", or `#[allow]`
to silence a lint without a reason in the same line. A check passes or the
code is fixed.

**Why.** Ratchets record problems instead of removing them.

**Checked by.** Clippy runs with `-D warnings`; the workspace lints forbid
`unsafe_code`; review rejects unexplained `allow`.

## Dependencies are chosen, not accumulated

**Rule.** A new Rust dependency needs a one-line reason in its commit, a license
on the allow list in `deny.toml`, and no known advisory. Prefer the standard
library. Lock files are committed and builds use `--locked`.

**Why.** Every dependency is attack surface and upgrade work, and this tool
runs on users' machines.

**Checked by.** `cargo deny check` in `cargo xtask check`.

## Errors tell the user what to do

**Rule.** Every error the user can see names what failed, why, and what to do
next, in the message catalog. Internal errors carry context. The tool never
panics on user input.

**Why.** A scaffold is used once per project; nobody reads its source to
understand an error.

**Checked by.** Review; tests for each refusal in the generation-safety spec.

## Commits and comments

**Rule.** Small conventional commits (`feat:`, `fix:`, `docs:`, `test:`,
`refactor:`, `chore:`, `ci:`, `build:`). Comments say why, only when the code
cannot. Commits, comments and test names carry no plan IDs, phase numbers or
audit labels; they state the behavior.

**Why.** Labels rot; behavior statements stay true.

**Checked by.** Review; commit message lint in CI (planned).
