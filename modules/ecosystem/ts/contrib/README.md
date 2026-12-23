## Develop

```sh
mise run dev      # every app and service; they restart when a file changes
mise run test     # the tests
bun run format    # formats the code and repairs what can be repaired
```

Bun manages the packages, and Turborepo runs the scripts of all of them and
remembers what did not change. Without mise, install the Bun version named in
`mise.toml` and use the scripts of the root `package.json`:

```sh
bun install
bun run dev
bun run check
```

## Check

For the TypeScript code this runs, in this order:

| Script | Fails when |
| --- | --- |
| `bun run lint` | Biome finds a format or a mistake, or a module uses syntax that leads around its borders |
| `bun run boundaries` | dependency-cruiser finds an import that crosses a border |
| `bun run typecheck` | TypeScript finds an error |
| `bun run test` | a test fails |
| `bun run build` | something cannot be built |

## Where things are

| Path | Holds |
| --- | --- |
| `libs/core/ts/` | Libraries of the TypeScript workspace |
| `biome.jsonc`, `tools/lint/` | Format and lint rules |
| `.dependency-cruiser.cjs` | Which part may import which |
