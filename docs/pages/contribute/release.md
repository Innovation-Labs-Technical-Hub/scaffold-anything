---
title: Release
description: Who releases, and the steps.
---

A person releases; nothing does it on its own. A release is a prerelease for
testers, made when a tag `v<version>` is pushed. A commit that is not proven is
refused.

1. Set the version in `Cargo.toml`, update `Cargo.lock`, remove the notes on this
   site about what the last release did not have, and merge that.
2. Name the commit to release once.
3. Wait for CI to pass on it.
4. Ask the gate, `cargo xtask release gate <commit>`, what still holds the
   commit back.
5. When a job of the platform workflow counts, run it for the commit.
6. Ask the gate again, tag the commit and push the tag.

[CONTRIBUTING.md](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/CONTRIBUTING.md#releases) has each command and what to do
when a step does not go as expected.
