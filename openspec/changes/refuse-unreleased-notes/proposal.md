## Why

The documentation site follows `main`, so a page marks what is "not released
yet". The release removes these notes by hand, and nothing noticed one that was
forgotten: the site would then say of the version it describes that it lacks
what it has.

## What Changes

- The release gate reads the pages in `docs/pages/` of the commit, and refuses it
  while one of them says "not released yet". It names each of these pages.
- It reads the texts of the catalog and of the command as well, because pages are
  generated from them.
- Markup inside the words does not hide the note.
- No generated part of a page has the note: nobody could remove it by hand.

## Capabilities

### Modified Capabilities

- `release`: what holds a commit back.

## Impact

`cargo xtask release gate`, which a person and the release workflow run. It asks
GitHub for the names of the files in the commit and for each page and text, about
thirty-five more requests. The version that is not released yet is refused until the pull
request that sets its number has removed the notes.
