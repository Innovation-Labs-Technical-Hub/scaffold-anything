# AGENTS.md

Instructions for work in this service, next to those of the whole repository.

- Read `README.md` for the layout and the commands, and
  `.principles/back-end.md` and `.principles/typescript.md` at the root for the
  rules.
- A rule of the business belongs in `domain/`, with a test that needs no
  database. A use case belongs in `application/` and gets what it needs as an
  interface. SQL and HTTP belong in `adapters/`.
- Need something of another module? Add it to that module's `src/index.ts`, as
  small as possible. Do not read its tables.
- Every query names the user (`ownerId`), and a row of somebody else is
  answered as if it did not exist.
- After a change of a `tables.ts`: `bun run migration`, and read the SQL it
  wrote. After a change of a route or of `contract/`: `bun run openapi`. The
  tests fail until you do.
- Refuse with `new Refusal(kind, code)`. Any other error is a defect: it is
  logged, and the caller gets status 500 without details.
- Do not open a file by a path relative to the working directory: `bun run dev`
  runs the service from the root of the repository, `start` and the tests from
  elsewhere. Resolve it from the module, with
  `new URL('<path>', import.meta.url)` as `src/migrate.ts` does.
  `bun run build` bundles into `dist/`, and there `import.meta.url` names the
  bundle. So keep such a path in a module directly in the `src/` of this
  service, keep the file in a folder beside `src/`, and copy that folder in the
  `Dockerfile`.
- The `dev` script names `services/sample-service`. Change its paths after a
  copy or rename of this directory.
