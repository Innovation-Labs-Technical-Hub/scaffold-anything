## Why

The first run on real systems found two faults of the desktop app that no test on a
developer's machine showed. On Ubuntu 24.04 the program ended with a trace, because
that system refuses the sandbox of the web view to a program it does not know. On
Windows the type of a script came from a list that every program can change.

## What Changes

- The app says why it cannot start when a system refuses the sandbox, and a command
  prints the profile that allows it for this program alone.
- The shell has the types of its files itself.

## Capabilities

### Modified Capabilities

- `wails-desktop`: the sandbox of the web view, and the types of the files.

## Impact

The desktop app, its workflow and its README. `bun run start` makes its program at a
fixed place.
