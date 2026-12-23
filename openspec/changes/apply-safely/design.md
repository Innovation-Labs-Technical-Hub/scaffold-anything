## Context

`.design/engine/plan-and-apply.md` holds the design. This page records the
choices made while building it.

## Decisions

- **One work directory per target**, `.<name>.scaffold-staging` beside it, with
  a lock file held while a run is alive. A second run sees the lock and
  stops. A work directory without a live lock is left over from a killed run.
- **New or empty target: one rename.** The finished tree is renamed onto the
  target. The system does this in one step or not at all.
- **Existing directory: journal.** The journal lists every step before the
  first one. The user's file is moved into the work directory, then the new
  file is linked into place, which fails when something appeared there
  meanwhile. Undo reads the journal and looks at what is on disk, so it can
  itself be interrupted.
- **An interrupted change is undone, not finished.** The user gets back what
  they had and decides again.
- **The directory the user stands in is not replaced.** Renaming over the
  current directory would leave the shell in a deleted one, so `scaffold new .`
  uses the journal.

## Risks

- Power loss is not covered: files are not synced to disk one by one.
- Network file systems without locks are refused with the system's error.
