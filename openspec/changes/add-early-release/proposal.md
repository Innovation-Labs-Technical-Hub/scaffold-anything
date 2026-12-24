## Why

The default path works, and the only way to try it is to build the tool from
source. Testers need a binary they can download and check, while the other
stacks are built. A release must not come from a commit that CI did not prove.

## What Changes

- A tag makes a prerelease with one archive for each of Linux, macOS and
  Windows on x86_64 and aarch64, a bill of materials for each, their checksums and build
  provenance.
- The release page says how to check a download and lists the tested
  combinations that the binary holds.
- The release is refused unless CI passed in full on the tagged commit, and so
  did every job of the workflow that proves the apps which proves something
  offered.
- The command generates the same bytes on every system it is released for.

## Capabilities

### New Capabilities

- `release`: what a tester can download, and from which commit it is cut.

### Modified Capabilities

None.

## Impact

A new workflow and repository tasks. The command itself does not change. The
sources are checked out with Unix line ends on every system. Nothing is
published to a package registry, and the builds are not signed.
