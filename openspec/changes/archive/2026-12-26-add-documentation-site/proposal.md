## Why

Everything a tester or a contributor needs to know is spread over the README,
the design records and the specs. Somebody who has never seen `scaffold` has no
place to start, and hand-written reference lists fall behind the command and the
catalog.

## What Changes

- A documentation site in English, built from `docs/`: Start, Guides,
  Reference, Help and Contribute.
- Reference pages are written from the command, the catalog and the modules when
  the site is built, so they cannot fall behind.
- `cargo xtask docs`, part of `cargo xtask check`, builds the site and refuses a
  link that leads nowhere, or a quoted message the command does not print.
- `cargo xtask docs browser`, run by CI, reads every page in a real browser.
- The site is served below `/scaffold-anything/` on GitHub Pages. A workflow of
  its own publishes each commit of `main` that `ci` passed on.

## Capabilities

### New Capabilities

- `documentation-site`: what the site says, what its check refuses and when it
  is published.

## Impact

A new `docs/` directory with its own npm packages, a new step of
`cargo xtask check`, one more `npm ci` before the check, and a new workflow with
the right to write the Pages site. What `scaffold` does and writes does not
change.
