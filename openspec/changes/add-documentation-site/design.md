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

- **Messages are quoted and checked**, not generated: an entry needs a cause and
  what to do, which only a person writes. A new problem message without an entry
  fails the check.
  Texts of error types are made from the types by matches that name every
  variant, so a new one does not build until it is there.
- **The browser is a task of its own.** `cargo xtask docs browser` needs a
  browser, so it is not part of `check`. CI runs it as steps of the `check` job
  and not as a new job: the release gate refuses a commit for any job that did
  not succeed.

## Risks

Addresses a script makes while a page runs are not seen by the link check. The
one such part is the search; the browser task follows its requests.
