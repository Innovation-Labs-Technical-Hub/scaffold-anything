## Why

`scaffold new` did not end when its terminal was closed at a question. It went
on with a whole processor core, and only `kill -9` ended it. Reading a terminal
that is gone gives nothing, at once; the library that reads the keys then reads
again and again within one call, so the request to stop was never looked at.

## What Changes

- An open question is watched from outside. When it should have ended and has
  not, or its terminal is gone, the command ends as a stopped one: exit code
  130, nothing written. That holds between two questions too.
- This does not rely on the signal about the closed terminal, which only the
  first process of the session gets.
- A run that is writing when its terminal is closed undoes what it did, as
  before. There is a test for it now.

## Capabilities

### Modified Capabilities

- `generation-safety`: what a run does when its terminal goes away.

## Impact

Questions in `scaffold-prompt` and the end of a stopped run in `scaffold-cli`.
`rustix`, which was in the lock file already, looks whether the terminal is
still there. Nothing changes on Windows, which ends the programs of a console
that is closed.
