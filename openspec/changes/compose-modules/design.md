## Context

The structure is in `.design/engine/`. This page records only what building
it decided.

## Decisions

- **Order by kind, then id.** The spec already says so; the design page said
  topological first. A module may require only modules of its own or an
  earlier kind, so ordering by kind puts requirements first without a sort
  that is harder to predict.
- **Interaction is computed from manifests**: same ecosystem, a shared JSON or
  TOML file other than the toolchain file, a contract one provides and the
  other consumes, or an explicit `interacts_with`.
- **One pass renaming.** All spellings are matched in one pass over the
  source, longest first, so a user's name that contains the sample is never
  renamed twice and never reported as a leftover.
- **Versions are compared, not substituted.** Module sources hold the real
  version, the catalog holds the same one, and the check fails when they
  differ. Rendering then has nothing to fill in.

## Risks

- A shared file with an unusual effect between two modules is not detected
  by the rules above; `interacts_with` is the way to declare it.
