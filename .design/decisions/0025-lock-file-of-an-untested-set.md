# 0025. A set of answers without a stored lock file

- Status: Accepted (tech lead); completes 0019
- Date: 2026-12-23

## Context

Options are tested in pairs, so a user can choose a set of answers whose
pairs are all tested and that is no stored combination itself. No stored lock
file is certain to fit such a project, and the tool may not run a package
manager.

## Decision

- Such a set stays available. The project is written without a lock file.
- The command says so before it writes and when it is done. The README of the
  project says to run the setup once and to commit the lock file that
  appears. The project's CI fails with that reason while the file is missing.
- A tested combination always gets its lock file, the defaults first of all.
- Whether a stored file fits is decided by what the two hold, not by which
  answers were given: a lock file fits when the workspaces it describes are
  exactly the manifests of the project. Answers that change no dependency,
  the license for example, so keep their lock file.

## Consequences

- Direct dependencies stay pinned by the catalog in every project. In one
  without a stored lock file, the first setup chooses the versions of what
  those need.
- `cargo xtask catalog` fails when a tested combination has no lock file that
  fits; `cargo xtask locks update` writes it.

## See

[engine/catalog.md](../engine/catalog.md#lock-files).
