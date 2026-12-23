# Spec first

## Behavior is specified before it is built

**Rule.** What users or other systems can observe is a requirement with
scenarios in `openspec/specs/`. A change to it starts as a proposal in
`openspec/changes/` and is merged into the specs when it is done.

**Why.** Reviewing a page is cheap, reworking code is not. The specs also stay
true, because every change passes through them.

**Checked by.** `mise run check` validates every spec and proposal strictly;
that a change of behavior has one is checked in review.

## Specs say what, design says how

**Rule.** A spec names no file, class or library. Structure and its reasons are
in `.design/`, and a decision that outlives a change has a record in
`.design/decisions/`.

**Why.** Behavior outlives the code that provides it.

**Checked by.** Review.
