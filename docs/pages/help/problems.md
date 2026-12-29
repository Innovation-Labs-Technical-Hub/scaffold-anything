---
title: Solve a problem
description: The messages of the command, what causes each and what to do.
---

<!-- quotes: error.prefix -->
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

<!-- message: error.edited_answers -->
```text
{file} holds other answers or another `[generator]` than scaffold wrote there, so nothing was written; put those back, for example from Git, or create another project for other answers
```

Not released yet. Somebody changed `.scaffold/answers.toml`. Put the answers and `[generator]` back as they were, for example with `git restore`; comments and formatting do not matter. For other answers, [create another project](/scaffold-anything/guides/answers-file/). If you took the file from an `answers.toml.scaffold-new` that version 0.0.2 wrote, you can also run 0.0.2 on the project once more.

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

## Answers that do not fit the questions

The command refuses these with exit code 1 and writes nothing. In the terminal,
a question can answer with `This cannot be used:` and the same text. Every key
and its values are listed under
[Questions and options](/scaffold-anything/reference/questions/).

<!-- message: flow.unknown_key_like -->
```text
`{key}` is not a known key; did you mean `{closest}`?
```

No question has this key, and one with a similar name exists. Correct the key.

<!-- message: flow.unknown_key -->
```text
`{key}` is not a known key
```

No question has this key. Remove it or correct it.

<!-- message: flow.not_asked -->
```text
`{key}` does not apply with the other answers; remove it
```

The key belongs to a question that your other answers do not ask. Remove it.

<!-- message: flow.held_back -->
```text
leave out of the answers what is not offered yet:
  - `{key}`: `{value}`. {reason}
```

The answers choose something this version does not offer. Each line names one and why. Leave them out. See [Limits of this version](/scaffold-anything/help/limits/).

<!-- message: flow.not_offered -->
```text
`{key}`: `{value}` is not offered with the other answers; choose from: {values}
```

This value cannot be combined with your other answers. Choose one of the values named.

<!-- message: flow.nothing_offered -->
```text
`{key}`: `{value}` is not offered; this version has no tested option here yet
```

This version has nothing tested to choose here. Leave the key out.

<!-- message: flow.needs -->
```text
`{key}`: `{value}` needs `{needed}`; add it, or leave `{value}` out
```

One choice is of no use without another. Add the other one, or leave this one out.

<!-- message: flow.wants_a_list -->
```text
`{key}` must be a list
```

Write the value in brackets, such as `["web"]`.

<!-- message: flow.wants_one_text -->
```text
`{key}` must be one text
```

Write one text, not a list.

<!-- message: flow.name -->
```text
`{key}`: `{value}` cannot be used: {reason}
```

A name you gave cannot be used. The reason says why. Give another.

## A mistake in an answers file

The command shows these after the name of the file, as in
`error: answers.toml: ` and the text. See
[Use an answers file](/scaffold-anything/guides/answers-file/). Exit code 1.

<!-- message: given.syntax -->
```text
it is not valid TOML: {reason}
```

The file is not valid TOML. The reason names the line.

<!-- message: given.schema_missing -->
```text
`schema` is missing; add `schema = 1`
```

The line with the number of the format is missing. Add it at the top.

<!-- message: given.schema_unknown -->
```text
`schema` is {found}, and this version of scaffold reads 1
```

The file has another format number than this version reads.

<!-- message: given.type -->
```text
`{key}` must be {expected}
```

A value has the wrong type. Write what is expected.

<!-- message: given.name -->
```text
`{key}` cannot be used: {reason}
```

A name in the file cannot be used. The reason says why.

<!-- message: given.unknown_key -->
```text
`{key}` is not a known key
```

`[generator]` has a key that is not known. `scaffold` writes that table itself: remove it from an answers file of your own.

## Arguments the command does not take

A wrong or unknown argument, and `--default` together with `--answers`, are
refused with `error: `, the reason and the usage. Exit code 2. See
[Commands](/scaffold-anything/reference/commands/).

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

You pressed Ctrl+C, the terminal was closed, or the system ended the command. Run it again. Exit code 130.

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

The project could not be put together. That is a fault of `scaffold`, and so is
a message about modules or templates that is not on this page. [Report it](/scaffold-anything/help/report/).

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

<!-- message: doctor.edited_answers -->
```text
The answers were changed, and `scaffold new` refuses until they are as they were:
```

Not released yet. Somebody changed an answer in the file named below the message. Put it back as it was; `scaffold new` says the same. Exit code 1.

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

<!-- quotes: doctor.agents -->
Under `Agent files that need attention:` it lists what it found, one line each.
The sync is `mise run agents:sync`, or `npm --prefix tools run sync:agents`.

<!-- message: finding.agents_missing -->
```text
AGENTS.md is missing: it is the only instruction file
```

`AGENTS.md` was removed. Restore it from Git.

<!-- message: finding.agents_too_large -->
```text
AGENTS.md has {bytes} bytes, more than the 32768 some agents read: move procedures into skills
```

The file is longer than some agents read. Move procedures into skills.

<!-- message: finding.claude_missing -->
```text
CLAUDE.md is missing: run the sync to create it
```

Run the sync.

<!-- message: finding.claude_not_an_import -->
```text
CLAUDE.md must contain only `@AGENTS.md`: move its content into AGENTS.md
```

Something was written into `CLAUDE.md`. Move it into `AGENTS.md`.

<!-- message: finding.link -->
```text
{path} is a symbolic link, and the sync writes only plain files: remove the link, then run the sync
```

A link stands where the sync writes. Remove it and run the sync.

<!-- message: finding.in_the_way -->
```text
{path} is a file where a directory belongs, or the other way around: move it away, then run the sync
```

A file and a directory are in each other's place. Move it away and run the sync.

<!-- message: finding.invalid_skill -->
```text
{path}: {reason}
```

A skill is not valid. The path names it and the reason says what is wrong. Repair the source under `.agents/skills/`.

<!-- message: finding.generated_missing -->
```text
{path} is missing: run the sync
```

A copy of a skill is missing. Run the sync.

<!-- message: finding.generated_differs -->
```text
{path} differs from its source: edit the source under .agents/skills, then run the sync
```

A copy was edited, or its source changed. Edit the source, then run the sync.

<!-- message: finding.generated_stale -->
```text
{path} has no source file: move it to .agents/skills to keep it; the sync removes it
```

A copy has no source any more. Move it to `.agents/skills/` to keep it.

<!-- message: finding.skill_without_source -->
```text
{path} has no source: move it to .agents/skills and run the sync
```

A skill was written into a directory of one agent only. Move it to `.agents/skills/`.

It can also fail to read the agent files:

<!-- message: agents.io -->
```text
{path}: {reason}
```

A file or directory of the agent files could not be read. Remove the cause the system names.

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

<!-- message: refusal.dangling_link -->
```text
{path} is a symbolic link that leads nowhere
```

The directory you named is a link to something that is not there. Name another directory, or repair the link.

<!-- message: refusal.directory_name -->
```text
a directory cannot be named `{name}`: {reason}
```

A directory that the command would create has a name that Linux, macOS or Windows refuses. The reason says which rule. Give another name.

<!-- message: refusal.link -->
```text
{path} is a symbolic link where the project has a directory; scaffold does not write through links
```

A directory of the project was replaced by a link. Put a real directory there and run the command again.

<!-- message: refusal.in_the_way -->
```text
{path} is not a directory, but the project needs one there
```

A file stands where the project needs a directory, for example a file named `services`. Move or rename it and run the command again.

<!-- message: refusal.foreign_staging -->
```text
{path} is where scaffold prepares files, but scaffold did not make what is there; look at it, move it away and try again
```

Something that `scaffold` did not make has the name it prepares files under. Look at it, move it away and run the command again.

<!-- message: refusal.other_owner -->
```text
{path} belongs to another user; run the command as that user, who can also restore what a killed run changed
```

A run of another user left files there. Run the command as that user.

<!-- message: refusal.unfinished -->
```text
an earlier run was killed while it changed {path}
```

A run was killed there while the command was looking. Run `scaffold new` on that directory to restore the files.

<!-- message: refusal.io -->
```text
cannot {action} {path}: {reason}
```

The system refused to read or write a path, for example for missing permission or a full disk. The reason is what the system said. Remove the cause and run the command again.

<!-- message: refusal.not_undone -->
```text
{reason}; undoing the change failed too: {reason}; run the command again to restore the files
```

Writing failed, and putting the files back failed too. Remove the cause named first, then run the command again: it restores the files.

A path that cannot be part of a project is refused with one of these. It comes
from what `scaffold` recorded in the project: restore `.scaffold/` from Git.

<!-- message: path.name -->
```text
`{path}` is not a portable path: {reason}
```

A name in the path cannot be stored on every system.

<!-- message: path.not_ascii -->
```text
`{path}` is not a portable path: it has characters that platforms store differently
```

The path has characters outside ASCII.

<!-- message: path.git_directory -->
```text
`{path}` leads into a `.git` directory
```

The path leads into Git's own directory.

<!-- message: path.too_long -->
```text
`{path}` is longer than 180 characters
```

The path is too long for tools on Windows.

## After creating a project

### `bun install` says that it blocked a postinstall

That is expected. Bun does not run the install script of a package unless the
project trusts it. The project installs, checks and builds without it.

### CI says that the lock file is missing

The set of answers has no tested lock file. Run the setup once and commit the
lock file that appears.

### `bun: command not found`

mise installed Bun and is not activated in this shell.
[Activate it](https://mise.jdx.dev/getting-started.html#activate-mise), or write
`mise exec -- bun` in place of `bun`.

### A port is in use

It says `port is already allocated`, `Is port 3001 in use?` or
`Port 3000 is already in use`. Another program has the port, often a second
project. Stop that one with Ctrl+C and `docker compose down`.

If it is your own PostgreSQL on port 5432, give the container another port, in
each terminal you work in:

```sh
export POSTGRES_PORT=5433
export TEST_DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5433/postgres
```

Change the port in `DATABASE_URL` and `DATABASE_ADMIN_URL` too, in the settings
of `services/api/`.

### The database does not answer

It says `connect ECONNREFUSED 127.0.0.1:5432` or that the tests need PostgreSQL.
Run `docker compose up --detach --wait`.

### The settings are not valid

The service names each setting that is missing or wrong. In development,
`mise run setup` writes the settings when their file is missing. On a server, set
them in the environment. See
[Service and web settings](/scaffold-anything/reference/settings/).

### The service needs a role of its own

`DATABASE_URL` has the user of `DATABASE_ADMIN_URL`. Name another user and
password there: `bun run migrate` creates that role.

### No mail arrives

In development every mail goes to <http://localhost:8025> and none to a real
mailbox. `docker compose ps` has to list `mailpit`. If it does not, run
`docker compose up --detach --wait`, then sign in: that sends the link again.

### The web app shows an error

| It says | Do |
| --- | --- |
| "Confirm your address first. We have sent you the link again." | Follow the link in the newest mail |
| "This link does not work any more" | To confirm your address, sign in: a new link is sent. For a new password, choose "Ask for a new link" |
| "Too many attempts. Wait a minute, and try again." | Wait. If everybody sees it on a server, see [Deploy your project](/scaffold-anything/guides/deploy/#containers) for when `CLIENT_IP_HEADER` helps, and where not to set it. A web app in a container before a public Worker shares one count: see [Cloudflare Workers](/scaffold-anything/guides/deploy/#cloudflare-workers) |
| "This page could not be shown", or "The service does not answer. Try again in a moment." | Usually the service or the database does not run. Look at the output of `mise run dev`, and run `docker compose up --detach --wait` |
