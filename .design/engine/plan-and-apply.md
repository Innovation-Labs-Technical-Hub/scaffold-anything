# Plan and apply

Every write goes through a plan. A plan is computed in memory, shown, and only
then applied. The crate is `scaffold-plan`; it knows nothing about modules or
questions, only a tree of files and a directory.

## Targets the tool will write to

| Target | Allowed | How |
| --- | --- | --- |
| Path does not exist, or empty directory | Yes | One rename |
| Directory with only `.git` (fresh `git init`) | Yes | Journal; `.git` untouched |
| Empty directory a rename cannot replace: the current directory, a mount point, a parent closed to the user | Yes | Journal |
| Directory the tool generated (has `.scaffold/` state) | Yes | Journal, with conflict handling |
| Any other non-empty directory, a file, a link that leads nowhere | No | Refused |

A directory that would be created must have a name every platform can store.
Windows reads some paths as other paths (`ends.` as `ends`, `con` as a device,
`a:b` as a place on drive `A`), so there the names are checked as they were
typed.

`--force` does not exist. A user who wants to generate into a full directory
generates elsewhere and moves files themselves.

`scaffold new` on a project it generated writes that project again from its
stored answers. Other answers are refused: changing a choice belongs to the
later commands `add` and `update`. That holds for answers given to the command
and for an answer changed in `.scaffold/answers.toml`. What the answers were is
not recorded, only the hash of the file as the tool wrote it. The answers in the
file are therefore written in the tool's own form, with the `[generator]` the
file names, and that hash is compared. Comments, line endings and what a
formatter does change nothing in it. The form can only change together with a way
to know the older ones.

## The plan

For each path of the desired tree, and each path recorded before:

| State | Meaning |
| --- | --- |
| `create` | The file does not exist |
| `unchanged` | The file exists with the desired bytes |
| `update` | The tool wrote it and the user has not changed it since: its hash equals the recorded one |
| `conflict` | The file differs from what the tool last wrote |
| `remove` | The tool wrote it before, no longer wants it, and the user has not changed it |
| `orphan` | Like `remove`, but the user changed it: kept, and reported |

`--dry-run` prints the plan and stops. A run in a terminal asks once before it
writes. `--default` and `--answers` do not ask: nothing they do can lose a
user's change.

## Conflicts

The user's file stays. The tool's version is written next to it as
`<name>.scaffold-new`; when that name is taken by other content, as
`<name>.scaffold-new-2` and so on. The run ends with exit code 3, so that a
script notices.

The stored answers are the exception. Once the answers are known to be the same,
only their form is the user's: the file is kept, with its old `[generator]`, and
stays recorded as it was written. A second file would not help: whoever took it
would have a `[generator]` that the record does not know, and be refused.

A three-way merge for formats with a merger is possible later: its base would
be the previous version's output, which needs that version's modules. It is
not built.

## Apply

A run owns one work directory, and holds a lock on a file in it for as long as
it lives. A second run sees the lock and stops. With the lock held, everything
the plan looked at is compared once more: two runs can plan at the same time,
and the second plan is wrong as soon as the first run has written. A work
directory without a live lock is left over from a killed run.

**One rename.** The tree is written to `.<name>.scaffold-staging` beside the
target and renamed onto it. The system does that in one step or not at all, so
a kill at any moment leaves the target as it was or complete.

**Journal.** The new files are written to `.scaffold-staging` inside the
target. The journal, which lists every step, is written before the first one.
Then, file by file, the user's file is moved into the work directory and the
new one is linked into its place, which fails when something appeared there
meanwhile. A file that no longer has the content the plan saw stops the run. A
replaced file keeps its permissions.
The work directory is removed last.

On an error, on Ctrl+C or when its terminal is closed, the steps are undone from
the journal before the command ends. After a kill the next `scaffold new` on
that directory undoes them first and says so; `scaffold doctor` reports the
state. The undo looks at what is on disk and not at how far the journal says it
came, so it can be interrupted itself. It removes a file only when this run put
it there, which the prepared copy tells: the same content alone can be another
run's work. A file the user changed after the kill is kept and named.

The tool recognises its work directory by the text in the lock file and by the
kind of every entry, never by names alone, and follows no link in it: a cloned
project could bring one that leads elsewhere. A directory without that text,
or of another user, is refused and not touched. A journal also shows whose the
directory is, when it is inside a target and can be read as one; beside a
target the tool never writes one. Files somebody else put next to the tool's
are kept, and do not hide the journal of a killed run.

What a run left that was killed after its last step is removed by the next one.

Not covered: power loss. Files are not synced to disk one by one.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Done |
| 1 | Failed or declined; `doctor` found something that needs attention |
| 2 | The command cannot be used like this |
| 3 | Done, and files the user changed were kept |
| 130 | Stopped by Ctrl+C, a signal or the end of its terminal; nothing was changed |

## Recorded state

`.scaffold/files.toml` holds, for every file the tool wrote, its path, the
SHA-256 of the bytes written and the module that owns it. This is what lets a
later run tell a user's change from the tool's own output without storing old
contents.
