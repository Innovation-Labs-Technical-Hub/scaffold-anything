# Release Specification

## Purpose

What a tester can download, and from which commit it is cut. Design:
`.design/distribution.md`,
`.design/decisions/0030-release-from-proven-commit.md`.

## Requirements

### Requirement: An archive for each system

A release SHALL hold one archive for each of Linux, macOS and Windows on x86_64
and on aarch64, and a `SHA256SUMS` file that names every archive. An archive
SHALL hold the command and the licenses of the tool and of everything that is
built into it.

#### Scenario: Download and check

- **WHEN** a tester downloads the archive of their system and `SHA256SUMS` and runs the documented commands
- **THEN** the check reports the archive as correct, the archive unpacks into one directory, and the command at the documented path in it prints the version of the release for `--version`

#### Scenario: Licenses in the archive

- **WHEN** an archive is unpacked
- **THEN** it holds the license of the tool, its third-party notices, the license files of every library linked into the command and the notices of what the toolchain links into it

### Requirement: A bill of materials for each system

A release SHALL hold, for each archive, a CycloneDX bill of materials of the
command in it: every Rust library from elsewhere that it depends on, with
version and license, and which needs which. Libraries only for tests and build
scripts are left out. What the toolchain links into the command is not named: the
Rust standard library, musl and libunwind on Linux, and the Microsoft C runtime
on Windows. `SHA256SUMS` SHALL name it.

#### Scenario: Bill of materials

- **WHEN** a release is assembled
- **THEN** each archive has beside it the list of the libraries its command is built with, the checksums name the list, and a release without one is refused

### Requirement: Same project on every system

The released command SHALL create the same bytes from the same answers on every
system it is released for, and a release MUST be refused when one differs for a
combination that is compared.

#### Scenario: Sources with other line ends

- **WHEN** the repository is checked out on a system that uses other line ends
- **THEN** the sources built into the command have the same bytes as everywhere else

#### Scenario: One system writes something else

- **WHEN** the command of one system records other bytes for a project than the others
- **THEN** no release is assembled, and the system and the file are named

### Requirement: Released only from a proven commit

A release SHALL be created only when the newest run of CI on the tagged commit
passed with every job, and the newest run on it of the workflow that proves the
apps passed every job that counts. Otherwise it MUST be refused with the reason.

#### Scenario: Matrix not green

- **WHEN** a job that counts failed for the tagged commit
- **THEN** the release is refused and names the workflow and the job

#### Scenario: Workflow that did not run

- **WHEN** CI, or the workflow that proves the apps while one of its jobs counts, has no finished run for the tagged commit
- **THEN** the release is refused and names the workflow

#### Scenario: Run that failed without a failed job

- **WHEN** the newest run of a workflow did not succeed although each of its jobs did
- **THEN** the release is refused and names the workflow and how the run ended

#### Scenario: Run of only some systems

- **WHEN** the newest run of a workflow passed without one of its jobs
- **THEN** the release is refused and names the missing job

#### Scenario: Run for a pull request

- **WHEN** the only green run for the commit was made for a pull request
- **THEN** the release is refused

#### Scenario: Proven commit

- **WHEN** CI and every job that counts passed on the tagged commit
- **THEN** the release is not refused

#### Scenario: Tag of another version

- **WHEN** the tag is not `v` followed by the version of the command
- **THEN** the release is refused and names both

### Requirement: Only what is offered holds a release back

A job of the workflow that proves the apps SHALL count only when it proves an
option that the tool offers. Which jobs count SHALL follow from the catalog and
the workflow of the tagged commit. A job that cannot be told to prove only
held-back options SHALL count.

#### Scenario: Held-back app that failed

- **WHEN** a job that proves only held-back options failed or did not run for the tagged commit
- **THEN** the release is not refused for it

#### Scenario: Option that becomes offered

- **WHEN** an option is no longer held back
- **THEN** the jobs that prove it count again, and one that failed or did not run refuses the release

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

### Requirement: An unfinished version, with its origin

A release SHALL be marked as a prerelease and carry a build provenance
attestation for every file. The job that holds the right to create a release
MUST NOT compile or run code of the repository or of its dependencies.

#### Scenario: Prerelease with provenance

- **WHEN** a tag is released
- **THEN** every file of the release has a provenance attestation, and the release is created as a prerelease for a tag that exists

#### Scenario: Publishing without building

- **WHEN** the release of a tag is published
- **THEN** the publishing job checks out and compiles nothing, and creates the release with a command written whole in the workflow, so that no earlier job can add to it, with the files that were attested

### Requirement: Every offered combination is compared

The comparison between the systems SHALL cover every tested combination that the
released command offers, each with one fixed name, short name, copyright holder
and year. A tested combination with an option that is held back is not compared,
because the released command refuses to create it. Answers that are offered but
are no tested combination are not compared.

#### Scenario: Every offered combination is created

- **WHEN** the command of a system is packed
- **THEN** it creates each tested combination it offers, and the record names each with its files

#### Scenario: Difference in one combination only

- **WHEN** one system records other bytes for one combination only
- **THEN** no release is assembled, and the system, the combination and the file are named

### Requirement: Notices of what the toolchain links

Each archive of a release SHALL hold the notices of the Rust standard library of
the toolchain that built its command, and the license texts for the files of the
standard library itself. An archive for Linux SHALL also hold the notice of musl
and the license of LLVM's libunwind, which are linked into its command. A release
MUST NOT be assembled from an archive that lacks one of them.

#### Scenario: Notices of the toolchain in an archive

- **WHEN** an archive is unpacked
- **THEN** it holds the notices of the Rust standard library and their license texts, and one for Linux also holds the notice of musl and the license of libunwind

#### Scenario: Archive without a notice

- **WHEN** a packed archive lacks one of these notices or, for Windows, the terms for the Microsoft code
- **THEN** packing fails and names the archive and what it lacks

### Requirement: Terms for the Microsoft code

Each archive for Windows SHALL hold the terms that the person who gets its command
agrees to for the code of the Microsoft C runtime linked into it, with the
copyright notice of the tool. A release MUST NOT be assembled from a Windows
archive that lacks them. The page of a release SHALL name the file that holds
them.

#### Scenario: Terms for the Microsoft code

- **WHEN** an archive is unpacked
- **THEN** one for Windows holds the terms for the Microsoft code with the copyright notice of the tool, and one for another system holds none

#### Scenario: Terms named on the release page

- **WHEN** the notes of a release are written
- **THEN** they name the file of a Windows archive that holds the terms for the Microsoft code

### Requirement: The release page says what the bills leave out

The page of a release SHALL say that the bills of materials do not name what the
toolchain links into the command: the Rust standard library, musl and libunwind
on Linux, and the Microsoft C runtime on Windows.

#### Scenario: Parts missing from the bills

- **WHEN** the notes of a release are written
- **THEN** they name these parts as not listed in the bills of materials

### Requirement: The release page says what a first use needs

The page of a release SHALL say what Microsoft says Windows does with an unsigned
program, with a link to each page it takes this from, and that nobody has tried
it, and MUST NOT tell the reader to turn a protection off. It SHALL name the
tools a project of each offered combination needs, with the versions the project
pins, and SHALL give for each offered combination the command, and the answers
file where it takes one. The README of the repository SHALL say the same.

#### Scenario: Stopped by Windows

- **WHEN** the notes of a release are written
- **THEN** they say what Microsoft says SmartScreen and Smart App Control do with an unsigned program, link those pages, allow running it only after a correct check, say that nobody has tried it, and tell nobody to turn a protection off

#### Scenario: Tools before a project

- **WHEN** the notes of a release are written
- **THEN** they name for each offered combination the tools its project names, in the versions it names, and Docker for one that has containers

#### Scenario: Answers files on the page

- **WHEN** the notes of a release are written
- **THEN** they give for each offered combination a command that creates it, with the answers file it reads

#### Scenario: README agrees with the page

- **WHEN** the catalog or what a project needs changes
- **THEN** a check fails while the README lacks what the page says

### Requirement: No page about something that is not released

A commit MUST be refused while a page of the documentation site in it, or a text
that a page is generated from, says that something is "not released yet".

#### Scenario: Page about something that is not released

- **WHEN** a page in `docs/pages/` of the commit has the note, in any case and also over two lines
- **THEN** the release is refused and names each page that has it

#### Scenario: Note with markup inside its words

- **WHEN** a part of the note is bold, in a link or in a tag, or the note goes on in the next line of a quotation
- **THEN** the release is refused as for the plain note

#### Scenario: Note in a text that a page is generated from

- **WHEN** a text of the catalog or of the command has the note, and no page in `docs/pages/` does
- **THEN** the release is refused and names the file of that text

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
