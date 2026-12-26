---
title: Preview and update a project
description: Show what would be written, run the command again, and keep your changes.
---

## Show without writing

```sh
scaffold new shop --default --dry-run
```

<!-- quotes: plan.dry_run -->
For a new directory it shows the answers and every file it would write. In a
project that exists it shows only the plan: each file under one of the groups
below. It ends with `Nothing was written.` and changes nothing.

## Run it again

In a project that `scaffold` generated, the same command writes again what is
missing or outdated. It uses the answers stored in `.scaffold/answers.toml`.
Files you deleted on purpose come back too, such as those of the sample. Commit
first: then `git status` shows what the command changed, and Git can undo it.

```sh
scaffold new shop --default
```

The plan lists every file under one of these:

<!-- quotes: plan.unchanged, plan.create, plan.update, plan.remove, plan.orphan, plan.conflict -->
| Group | Means |
| --- | --- |
| `unchanged` | It already has the right content |
| `create` | It is missing and is written |
| `update` | You did not change it, and it is replaced |
| `remove` | You did not change it, and it is not needed any more |
| `orphan: not needed any more, but you changed it, so it is kept` | Kept |
| `conflict: you changed it, so it is kept` | Kept, and the new version is written next to it |

In a terminal, `scaffold new shop` without `--default` shows the plan and asks
before it writes a change. Without a terminal it needs `--default` or
`--answers`.

Answers that differ from the stored ones are refused: the command names the keys
and writes nothing. It does not add a platform to a project. An answer that was
changed in `.scaffold/answers.toml` is refused as well (not released yet: version
0.0.2 goes by the changed answer).

For other answers, create another project and move your own files there.

## Files you changed

The command never overwrites a file you changed. It writes the new version next
to it, with the ending `.scaffold-new`, and ends with exit code 3. Compare the
two, keep what you want in your file and delete the other. As long as your file
differs from what the command would write, a later run reports the conflict
again. A dry run shows the conflict, writes nothing and ends with exit code 0.

When only comments or the format of `.scaffold/answers.toml` changed, the file is
kept and no second one is written (not released yet).

## A run that was killed

When a run was killed while it changed a project, the next `scaffold new` puts
every file back first and says so. A file that was changed again since is kept
as it is, and named. `scaffold new --dry-run` and `scaffold doctor` only say
that a run was killed, and change nothing.
