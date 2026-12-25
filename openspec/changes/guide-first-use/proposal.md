## Why

A first try of the 0.0.1 prerelease on Windows showed places where a tester
without help would stop or guess: no word on Windows warnings, no description of
the answers file, no list of the tools a project needs, a blocked install script
nothing explains, a refusal that names one held-back option of several and does
not say "not yet", and paths that start with `\\?\`.

## What Changes

- The release page and the README say what Microsoft says Windows does with an
  unsigned program, which tools a project needs, and give the answers file or
  command for every tested combination the command offers.
- `scaffold new --help` describes the answers file.
- A refusal names every held-back option in the answers, says it is not offered
  yet, and gives the reason of the catalog.
- No path the command writes on Windows starts with `\\?\`.
- The README of a project with a web app says that `bun install` blocks a
  postinstall.

## Capabilities

### Modified Capabilities

- `release`: what the page of a release says about a first use.
- `answers-file`: the documented answers files.
- `question-flow`: the refusal of held-back options.
- `generation-safety`: how paths are written on Windows.
- `project-check`: a directory typed with the prefix is written without it.
- `generated-baseline`: the README explains the blocked install script.

## Impact

`scaffold new`, `scaffold doctor`, the release notes of later releases,
`README.md` and the README of generated projects with a web or a mobile app.
The page of a release that exists is not changed.
