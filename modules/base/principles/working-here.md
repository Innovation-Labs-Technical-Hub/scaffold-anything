# Working here

## Read before you change

**Rule.** Whoever changes something has read the principles, the design page
and the spec for that area.

**Why.** Most discussions in a review are about a rule that takes two minutes
to read.

**Checked by.** Review.

## One command proves the repository

**Rule.** `mise run check` runs every check there is, and it passes before a
commit. A new check is added to that command, not next to it.

**Why.** What runs on a laptop must be what runs everywhere else.

**Checked by.** Review; the behavior is specified in
[`openspec/specs/repository-checks/`](../openspec/specs/repository-checks/spec.md).

## Agent files have one source

**Rule.** Instructions are in `AGENTS.md` and skills in `.agents/skills/`.
`CLAUDE.md` only imports the first, and `.claude/skills/` is a generated copy of
the second.

**Why.** Copies edited by hand give each agent its own version of the rules.

**Checked by.** `mise run check` (`tools/agent-files.mjs`).

## A failing check is repaired, not silenced

**Rule.** No check is weakened, skipped or given a list of exceptions to make a
change pass. An exception that is right has its reason on the same line.

**Why.** An exception without a reason stays forever, because nobody dares to
remove it.

**Checked by.** Review.
