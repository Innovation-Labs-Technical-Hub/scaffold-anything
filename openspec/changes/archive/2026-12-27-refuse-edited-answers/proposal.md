## Why

`scaffold new` on a project goes by the answers stored in it, and took them as
they were. Somebody who edited `.scaffold/answers.toml` got the files of other
answers without a word: a changed license replaced `LICENSE`, and without the
web app in the list its files were deleted. The design says that other answers
are refused, and `scaffold doctor` saw the edit, but called it fine.

## What Changes

- `scaffold new` refuses a project whose stored answers are not those it wrote,
  before it writes or deletes anything. It names the file and says what to do.
- Comments, line endings and formatting in that file are the user's. The file is
  kept as it is, and no second one is written next to it.
- `scaffold doctor` lists changed answers apart from the edits that are fine, does
  not call the project in order, and ends with exit code 1.

## Capabilities

### Modified Capabilities

- `answers-file`: what an edit of the stored answers leads to.
- `project-check`: how such an edit is listed.

## Impact

The command, and what it knows about a project in `scaffold-plan`. A project
with untouched answers is brought up to date as before, also by a newer version
of the tool. Only the hash of what was written is known, so the answers in the
file are written in the tool's own form again and that hash is compared. The
form has been the same since 0.0.1, and a test keeps it.
