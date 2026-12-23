## Why

The first stack needs a workspace that several modules add members to. No
module can carry its lock file, some options only make sense with another one,
and only one service per project is tested.

## What Changes

- The catalog stores a lock file for each tested combination. A set of answers
  without one stays available: the project says how to make it, and its CI
  fails clearly until it is committed.
- An option can need another option of the same question.
- A question for names can be fixed to its default until other names are
  tested.
- A TypeScript workspace: Bun, Turborepo, TypeScript, Biome,
  dependency-cruiser and Vitest behind one `check` command, with the rules
  modules must keep.

## Capabilities

### New Capabilities

- `typescript-workspace`: what the TypeScript part of a generated project
  checks, and how.

### Modified Capabilities

- `catalog`: stored lock files.
- `question-flow`: options that need another, names that are fixed.

## Impact

`scaffold-catalog`, `scaffold-manifest`, `scaffold-questions`,
`scaffold-compose`, the command's messages, `cargo xtask` and the modules
`ecosystem.ts` and `library.kernel`.
