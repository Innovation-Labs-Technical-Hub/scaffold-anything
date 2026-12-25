## Set up

```sh
bun install
```

## Develop

```sh
mise run dev      # every service, and the web app if there is one
mise run test     # the tests
bun run format    # formats the code and repairs what can be repaired
```

While it runs, a service restarts when a file whose code it runs changes, its
own or one of a library in `libs/`. A change of a service's settings file, `.env`
in its directory under `services/`, restarts nothing: stop `mise run dev` or
`bun run dev` and start it again.

Without mise, `bun run dev` and `bun run test` do the same. Bun manages the
packages, and Turborepo runs the scripts of all of them and remembers what did
not change.

## Check

Then comes the code, which `bun run check` checks alone: first the lint and the
boundaries, then the others side by side.

| Script | Fails when |
| --- | --- |
| `bun run lint` | Biome finds a format or a mistake, or code that leads around the borders of a module or an app |
| `bun run boundaries` | dependency-cruiser finds an import that crosses a border |
| `bun run typecheck` | TypeScript finds an error |
| `bun run test` | a test fails |
| `bun run build` | something cannot be built |
| `bun run workers` | Wrangler cannot make a Cloudflare Worker of it. This needs no account |

## Where things are

| Path | Holds |
| --- | --- |
| `libs/core/ts/` | Libraries of the TypeScript workspace |
| `biome.jsonc`, `tools/lint/` | Format and lint rules |
| `.dependency-cruiser.cjs` | Which part may import which |
