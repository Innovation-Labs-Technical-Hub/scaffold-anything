---
title: Solve a problem
description: The messages of the command, what causes each and what to do.
---

Words in braces stand for your own paths, names and reasons. The command puts
`error: ` before an error.

## Before anything is written

<!-- message: error.no_terminal -->
```text
there is no terminal to ask questions in; use `--default` to take every default, or `--answers <FILE>` to give the answers
```

There is no terminal to ask in, as in a script. Use `--default` or an answers file. Exit code 2.

<!-- message: error.no_directory -->
```text
name the directory of the project: `scaffold new <DIRECTORY> --default`
```

`--default` was given without a directory. Name the directory. Exit code 2.

<!-- message: error.no_name -->
```text
`project.name` is missing, and no directory was given to take a name from
```

The answers file has no name and no directory was given. Add `name` under `[project]`, or name the directory.

<!-- message: error.name -->
```text
`project.name`: {reason}
```

The name of the project cannot be used, for example it has a line break. Give another name.

<!-- message: error.slug -->
```text
`project.slug` is needed: {reason}; give a short name such as `my-project`
```

No short name can be made from the name. Give `slug` under `[project]`, or answer the question in the terminal.

<!-- message: error.answers_read -->
```text
cannot read the answers in {file}: {reason}
```

The answers file cannot be read. Check the path and that you may read it.

<!-- message: error.answers -->
```text
{file}: {reason}
```

The answers file has a mistake; the reason says which. Repair the file. See [Use an answers file](/scaffold-anything/guides/answers-file/).

<!-- message: error.other_answers -->
```text
{path} was generated from other answers; these differ: {keys}
```

The answers differ from those the project was generated from. Run the command without those answers, or create another project.

<!-- message: ask.problem -->
```text
This cannot be used: {reason}.
```

What you typed at a question cannot be used. Type something else; the reason says what is wrong.

<!-- message: ask.is_project -->
```text
it is already a scaffold project; run `scaffold new {directory}` to bring it up to date
```

You named a generated project at the question about the directory. Press Ctrl+C and run the command it names.

<!-- message: ask.unfinished -->
```text
an earlier run was killed there; run `scaffold new {directory}` to restore it
```

You named a directory where a run was killed. Press Ctrl+C and run the command it names.

<!-- message: ask.slug_note -->
```text
None fits the name of the project: {reason}.
```

No short name can be made from the name of the project. Type a short name, such as `my-project`.

## While it runs

<!-- message: error.cancelled -->
```text
Nothing was written.
```

You chose to stop. Nothing to do. Exit code 1.

<!-- message: error.stopped -->
```text
Stopped. Nothing was written.
```

You pressed Ctrl+C, or the system ended the command. Run it again. Exit code 130.

<!-- message: error.unfinished -->
```text
an earlier run was killed while it changed {path}; run the command without `--dry-run` to restore it first
```

A run was killed there, and `--dry-run` does not restore. Run the command without `--dry-run`.

<!-- message: done.restored -->
```text
An earlier run was killed while it changed {path}. Its changes were undone.
```

A run was killed, and this run put its changes back. Nothing to do; the command goes on.

<!-- message: done.restored_kept -->
```text
Kept as they are, because they changed again since: {files}.
```

Some of those files were changed again since. Look at the files it names.

<!-- message: doctor.unfinished -->
```text
An earlier run was killed while it changed {path}. Run `scaffold new {argument}` to restore the files.
```

`scaffold doctor` found a killed run. Run the command it names.

<!-- message: error.terminal -->
```text
the terminal cannot be used: {reason}
```

The terminal could not be used for the questions. Use `--default` or an answers file.

<!-- message: error.generate -->
```text
the project cannot be composed: {reason}
```

The project could not be put together. That is a fault of `scaffold`. [Report it](/scaffold-anything/help/report/).

<!-- message: error.sources -->
```text
the templates of this version are damaged: {reason}
```

The templates inside the command cannot be read. Download the command again and check it; if it stays, [report it](/scaffold-anything/help/report/).

## Plans and results

<!-- message: plan.dry_run -->
```text
Nothing was written.
```

The command ran with `--dry-run`. Run it without to write.

<!-- message: plan.conflict -->
```text
conflict: you changed it, so it is kept
```

You changed a file that the command would write. See [files you changed](/scaffold-anything/guides/preview-update/#files-you-changed).

<!-- message: plan.orphan -->
```text
orphan: not needed any more, but you changed it, so it is kept
```

You changed a file that the project does not need any more. Keep it or delete it.

<!-- message: done.conflicts -->
```text
Files you changed were kept: {count}. Compare each with its .scaffold-new file, keep what you want and delete the other.
```

Files you changed were kept. Compare each with its `.scaffold-new` file. Exit code 3.

<!-- message: done.no_lock_file -->
```text
It has no {file} yet. Run the setup once and commit the {file} that appears; the project's CI fails until then.
```

This set of answers has no tested lock file. Run the setup once and commit the lock file it writes.

<!-- message: review.no_lock_file -->
```text
Note: this exact set of answers has no tested {file}. The project is written without it. Direct dependencies stay at the tested versions; the first setup chooses the versions of what those need.
```

The same, said in the review. Nothing to do before writing.

<!-- message: review.repository -->
```text
Note: the directory lies inside another Git repository, {path}.
```

The new directory lies inside another Git repository. Choose another directory if you did not mean that.

## `scaffold doctor`

<!-- message: doctor.not_project -->
```text
{path} was not generated by scaffold
```

The directory has no `.scaffold/`. Name the directory of a generated project.

<!-- message: doctor.state -->
```text
What scaffold recorded cannot be read: {reason}
```

The files in `.scaffold/` are missing or damaged. Restore them from Git.

<!-- message: doctor.agents -->
```text
Agent files that need attention:
```

The copies of the skills differ from their source. See the next message.

<!-- message: doctor.agents_fix -->
```text
Edit skills in .agents/skills/ only, then run `npm --prefix tools run sync:agents`.
```

The same. Edit the source, then run the command it names.

## A directory is refused

<!-- message: refusal.not_empty -->
```text
{path} is not empty and was not generated by scaffold; it holds {files}
```

The directory holds files that `scaffold` did not write. A list of some follows, and a count when there are more. Name a new or empty directory.

<!-- message: refusal.not_a_directory -->
```text
{path} exists and is not a directory
```

You named a file. Name a directory.

<!-- message: refusal.busy -->
```text
another scaffold run is writing here; it uses {path}
```

Another run is writing there. Wait for it to end.

<!-- message: refusal.changed_meanwhile -->
```text
{path} changed while scaffold was working; nothing was written, run the command again
```

A file changed while the command worked. Run the command again.

<!-- message: refusal.bad_state -->
```text
{path}, where scaffold records what it wrote, cannot be used: {reason}
```

What `scaffold` recorded in the project cannot be read. Restore `.scaffold/` from Git.

## After creating a project

### `bun install` says that it blocked a postinstall

That is expected. Bun does not run the install script of a package unless the
project trusts it. The project installs, checks and builds without it.

### CI says that the lock file is missing

The set of answers has no tested lock file. Run the setup once and commit the
lock file that appears.
