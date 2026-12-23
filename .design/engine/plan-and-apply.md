# Plan and apply

Every write goes through a plan. A plan is computed in memory, shown, and only
then applied.

## Targets the tool will write to

| Target | Allowed | How |
| --- | --- | --- |
| Path does not exist | Yes | Created |
| Empty directory | Yes | Filled |
| Directory with only `.git/` (fresh `git init`) | Yes | Filled; `.git` untouched |
| Directory the tool generated (has `.scaffold/answers.toml`) | Yes, for `add` and `update` | Through a plan with conflict handling |
| Any other non-empty directory | No | Refused, with the list of the first entries found |

`--force` does not exist. A user who wants to generate into a full directory
generates elsewhere and moves files themselves.

## The plan

For each path of the desired tree:

| State | Meaning |
| --- | --- |
| `create` | The file does not exist |
| `unchanged` | The file exists with the desired bytes |
| `update` | The file exists, the tool wrote it, and the user has not changed it since (its hash equals the recorded hash) |
| `conflict` | The file exists and differs from what the tool last wrote: the user changed it |
| `remove` | The tool wrote it before, the new version no longer has it, and the user has not changed it |
| `orphan` | Same as `remove` but the user changed it: kept, and reported |

The plan is printed as a list grouped by state, with counts. `--dry-run`
prints it and stops. Interactive runs ask once to apply. Non-interactive runs
(`--answers`, `--default`, no terminal) apply only when the plan has no
`conflict`, unless `--yes` is given, and even then conflicts are never
overwritten: see below.

## Conflicts

A conflict is never resolved by overwriting. The options are:

1. keep the user's file and write the tool's version next to it as
   `<name>.scaffold-new` (default for non-interactive runs);
2. for formats with a merger, attempt a three-way merge: base = what the tool
   wrote last time (recomputed deterministically from the recorded answers and
   the previous version's modules, when that version's modules are available),
   ours = the new desired file, theirs = the user's file; offered only when
   the merge is clean;
3. skip the file.

## Apply

1. Write the whole new tree into a staging directory next to the target
   (`.<target>.scaffold-staging-<n>`), on the same filesystem.
2. Verify every staged file's hash against the plan.
3. For a new project: rename the staging directory to the target (one
   atomic rename when the target does not exist; for an empty existing
   directory, move entries in, then remove the staging directory).
4. For `add` and `update`: move each staged file over its target in plan
   order, after writing a backup list; on any failure, restore from the backup
   list and remove the staging directory.
5. Write `.scaffold/answers.toml` and `.scaffold/files.toml` last.

If the process is killed, the target is either untouched or complete except
for `.scaffold/` state, which the next run detects and reports.

## Recorded state

`.scaffold/files.toml` holds, for every file the tool wrote, its path, the
SHA-256 of the bytes written and the module that owns it. This is what lets an
update tell a user's change from the tool's own output without storing old
contents.
