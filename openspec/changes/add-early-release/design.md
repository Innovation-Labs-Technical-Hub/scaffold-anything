## Context

`.design/ci-matrix.md` says that a release is cut only from a commit whose tier 4
and tier 5 runs are green. Tier 4 is `ci.yml`, tier 5 is `platforms.yml`, which
somebody starts by hand while the options it proves are held back.
`.design/distribution.md` names the targets.

## Decisions

- **The release reads the runs of the commit; it does not run the tiers
  again.** For each tier the newest run decides, and every job it is made of
  must be there and have passed, so a run of only some systems does not count.
  A run for a pull request does not count either: it tested a merge, not the
  commit. The alternative, calling both workflows from the release, takes an
  hour for every tag and leaves a refusal as a skipped job without a reason.
- **The logic is in `cargo xtask release`.** The workflow only calls it, so it
  can be tested and tried by hand.
- **The publishing job compiles nothing.** It alone may write, so it runs only
  `gh release create`, written whole in the workflow: an argument from an
  earlier job could add a flag or name a file of its machine. The earlier jobs
  still decide what is in the files.
- **Six archives, each built and run on its own system.** Linux is linked
  statically against musl and Windows against its C runtime, so neither needs a
  library on the tester's machine.
- **The same project on every system is checked** by comparing what each binary
  records of the project it creates from one answers file.
- **The licenses of what is linked in travel in each archive.**
- **The bill of materials comes from the same list as the licenses**, one for
  each system, because the libraries differ between them. It is CycloneDX
  written by the release task, so no further tool or dependency is needed. It
  holds no time and no serial number.

## Risks

- A release is not possible while `platforms.yml` fails. That is intended.
- A person with the right to create releases can still make one by hand; the
  workflow cannot stop that.
