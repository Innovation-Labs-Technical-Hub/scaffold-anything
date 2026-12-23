## Commands

For TypeScript: `bun run lint`, `bun run boundaries`, `bun run typecheck`,
`bun run test`, `bun run build` and `bun run workers` run one part of the
check each, and `bun run format` repairs the format.

## Rules that are easy to break

- **Modules keep their borders.** A module in `services/<name>/modules/` is
  used through its `src/index.ts` only, and gets what it needs as arguments:
  no `fetch`, no `process`, no raw database. The rules and their reasons are in
  [`.principles/typescript.md`](.principles/typescript.md).
- **Versions are exact.** Add a package with `bun add --exact`, in the package
  that uses it, and commit `bun.lock`.
