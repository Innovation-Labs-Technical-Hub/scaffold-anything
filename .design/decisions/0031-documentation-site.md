# 0031. The documentation site is built with Astro Starlight

- Status: Accepted (owner)
- Date: 2026-12-26

## Context

A tester needs one place that says how to install `scaffold`, create a project
and look things up. The owner decided on a site in English, built with Astro
Starlight and published on GitHub Pages.

## Decision

- The site lives in `docs/`, with its own `package.json` and lock file. Nothing
  of it enters the command or a generated project.
- `cargo xtask docs`, part of `cargo xtask check`, writes the pages that come
  from the source, builds the site and follows every address of what was built,
  below the base path `/scaffold-anything/`.
- `cargo xtask docs browser` reads the built site with Playwright in Chromium,
  at the version the catalog pins for generated projects. CI runs it in the
  `check` job; it is not part of `check`.

## Consequences

- The check needs a second `npm ci`, in `docs/`.
- Of the packages named directly, those that build the site are MIT and
  `playwright` is Apache-2.0. Among what they bring in, a few are
  under other licenses than the ones a generated project accepts without a
  reason: `libvips` (LGPL-3.0-or-later, an optional part of the image tool of
  Astro, which the site does not use), `lightningcss` (MPL-2.0), and parts under
  BlueOak-1.0.0 and CC0-1.0. All run at build time only, and nothing of them is
  committed or published with the tool.
