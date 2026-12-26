## Context

The site has to state facts that the command, the catalog and the modules own.

## Decisions

- **Astro Starlight in `docs/`**, with its own `package.json` and lock file, so
  that nothing of it enters the command or a generated project.
- **Generated at build time, not committed.** `docs/pages/` holds what a person
  writes, with a marker where a generated part goes. `cargo xtask docs` writes
  the pages Astro reads into an ignored directory.
- **The link check reads the built site.** It resolves every address of the
  built pages against the built files, below the base path. A plugin of the site
  would check the links of the pages only, and could not be tested with the
  scenarios of this repository.

## Risks

Addresses a script makes while a page runs are not seen by the check. The one
such part is the search, whose index the check requires.
