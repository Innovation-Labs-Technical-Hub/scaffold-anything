## Why

An app for a phone or a desktop is proven on macOS, Windows and an Android
emulator, which only CI has. Its modules have to be tested before that, and
nobody may be offered them until then. Today an option in a tested combination
is offered at once.

Such an app can also need another version of a package than the web app next to
it: React Native brings its own renderer for one exact version of React.

## What Changes

- An option can be held back, with a reason. Its combinations are generated and
  tested like all others, and the questions do not show it.
- A task writes a tested combination as a user would get it, for the jobs that
  prove it.
- A pin can be for one module only, with a reason, next to the pin for all.

## Capabilities

### Modified Capabilities

- `catalog`: options held back, and a version for one module.
- `question-flow`: an option that is held back is not offered.

## Impact

Catalog, coverage and engine; the repository tasks. Nothing a user sees changes.
