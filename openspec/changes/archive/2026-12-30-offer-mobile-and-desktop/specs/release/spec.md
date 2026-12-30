## MODIFIED Requirements

### Requirement: The release page says what was tested

The page of a release SHALL list every tested combination built into the command
with its answers, say which of them the command does not offer yet and why, and
say how to check a download. When one of them is not offered, it SHALL say that a
release does not wait for the checks of its app. It SHALL say what was not tried
with the mobile and the desktop app. It SHALL say where macOS lets a blocked
program be allowed, and that this was not tried on a Mac.

#### Scenario: Nothing held back shown as proven

- **WHEN** the notes of a release name an option that is held back
- **THEN** they say that the release did not wait for the checks of its app

#### Scenario: Every option offered

- **WHEN** the notes of a release name no option that is held back
- **THEN** they do not say that a release skipped the checks of an app

#### Scenario: What was not tried with the apps

- **WHEN** the notes of a release or the README describe the mobile and the desktop app
- **THEN** they say that the iOS app was built and never opened, that no real phone was used, and that the desktop app was used with an account on Windows only, nobody having signed in on Linux or macOS

#### Scenario: Blocked on macOS

- **WHEN** the notes of a release are written
- **THEN** they say what a tester does when macOS blocks the unsigned command, only after a correct check, and that nobody has tried it

#### Scenario: Tested combinations on the page

- **WHEN** the notes of a release are written
- **THEN** they name every combination of the built-in catalog with its answers, and mark those with an option that is held back

## ADDED Requirements

### Requirement: The apps are proven every night

The workflow that proves the apps SHALL be scheduled every night on the default
branch, on every system. The last job of the run, when it gets a runner itself,
SHALL name as not tested each job that ended cancelled or failed without ever
having a runner, which is neither a fault of the code nor a pass. Saying so MUST
NOT let a job that did not pass end the run as passed.

#### Scenario: Night on every system

- **WHEN** the workflow runs by its schedule
- **THEN** it runs on every system that a run by hand names by default

#### Scenario: Job without a runner

- **WHEN** a job ended cancelled or failed without ever having a runner, and the last job got one
- **THEN** the run names it as not tested and says how to run it again, and does not call it a failure of the code

#### Scenario: Job that failed on a runner

- **WHEN** a job failed on a runner
- **THEN** the run names it as a failure and not as a job without a runner

#### Scenario: Job cancelled on a runner

- **WHEN** a job had a runner and ended cancelled
- **THEN** the run names it as cancelled before the end and as no pass, not as a failure

#### Scenario: Report that changes no result

- **WHEN** a job got no runner and the run has named it
- **THEN** that job still has not passed, and the release gate refuses the commit while it counts
