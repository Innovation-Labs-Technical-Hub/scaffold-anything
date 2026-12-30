## Why

The mobile and the desktop app were held back until the workflow that proves
them on their systems had passed. It has, so the tool offers both.

## What Changes

- The questions and the answers files offer mobile and desktop, alone or
  together. Each needs the back end and the web app.
- Every job of `platforms` counts for a release again, because what it proves is
  offered.
- `platforms` also runs every night on `main`, on every system.
- A job of it that got no runner is named in the run as not tested, when the
  last job gets a runner itself. The run does not pass for it, and nothing says
  that the code failed.
- The questions, the README, the documentation site and the release page say what
  was not tried: the iOS app was built and never opened, no real phone was used,
  and nobody signed in with the desktop app on Linux or macOS.

## Capabilities

### Modified Capabilities

- `question-flow`: the two apps are offered.
- `catalog`: what releases an option, said for options that are offered too.
- `release`: the release page, and the nightly proof of the apps.

## Impact

A release now waits for `platforms` on the tagged commit. Its newest run of that
commit decides, so a night without a runner holds a release back until the jobs
ran. `held_back` stays in the catalog format with no option using it.

A project of an earlier release does not get an app added: `scaffold new` does
not change the answers of a project.
