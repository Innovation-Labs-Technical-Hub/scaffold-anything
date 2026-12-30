# 0030. A release reads the runs of its commit

- Status: Proposed. The owner decided on 2026-12-24 which jobs count
- Date: 2026-12-24

## Context

[ci-matrix.md](../ci-matrix.md) said that a release is cut only from a commit
whose tier 4 and tier 5 runs are green. Tier 5, `platforms.yml`, is started by
hand while the options it proves are held back, and it has not passed. The owner
decided that an early release may be cut while its Android, iOS and macOS checks
are not green: only what proves something the tool offers holds a release back.

## Decision

The release workflow does not run the tiers. It asks GitHub for the runs of
`ci.yml` and `platforms.yml` on the tagged commit. The newest run of each decides,
and every job that counts must be there and have passed. Runs for pull requests
do not count.

Every job of `ci.yml` counts. A job of `platforms.yml` counts unless all it
proves is held back in `catalog/options.toml`: it proves the platforms whose
`apps/<platform>` directory it works in, and a job without one proves what the
jobs that need it prove. A job of which neither says anything counts. Both files
are read as they are in the commit. When no job of a workflow counts, it need not
have run.

## Consequences

- While an option is held back, the jobs that prove only it do not count, and the
  release page says that it did not wait for them. So it was with the mobile and
  the desktop app until 2026-12-30.
- Offering one brings its jobs back with no list to change. Both apps are offered,
  so a person makes sure before a tag that `platforms.yml` passed on the commit.
- `platforms.yml` also runs every night. That run is one of the commit's runs, so
  a night in which a job got no runner holds the release back until the job ran.
  The job `runners` only names such jobs. It proves nothing and is not expected
  by the gate.
- A job that proves an offered app has to name its directory, or is needed by
  jobs that do. Otherwise it always counts.
- A job that is added to one of the two workflows is added to the gate; a test
  fails until it is.
- A person who may create releases can still make one by hand.

The alternative, calling both workflows from the release, would prove the commit
again for every tag, take as long as both, and refuse with a skipped job and no
reason.

## See

[distribution.md](../distribution.md).
