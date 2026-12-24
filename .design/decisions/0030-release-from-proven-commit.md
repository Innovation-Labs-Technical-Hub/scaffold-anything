# 0030. A release reads the runs of its commit

- Status: Proposed
- Date: 2026-12-24

## Context

[ci-matrix.md](../ci-matrix.md) says that a release is cut only from a commit
whose tier 4 and tier 5 runs are green. Tier 5, `platforms.yml`, is started by
hand while the options it proves are held back.

## Decision

The release workflow does not run the tiers. It asks GitHub for the runs of
`ci.yml` and `platforms.yml` on the tagged commit. The newest run of each decides,
and every job a full run has must be there and have passed. Runs for pull
requests do not count.

## Consequences

- Before a tag, a person makes sure that both workflows ran on the commit, and
  starts `platforms.yml` by hand.
- While a job of `platforms.yml` fails, no release can be made, also when it
  proves only options that are held back.
- A job that is added to one of the two workflows is added to the gate; a test
  fails until it is.
- A person who may create releases can still make one by hand.

The alternative, calling both workflows from the release, would prove the commit
again for every tag, take as long as both, and refuse with a skipped job and no
reason.

## See

[distribution.md](../distribution.md).
