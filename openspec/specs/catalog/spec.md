# Catalog Specification

## Purpose

The single place where versions, modules and tested combinations are pinned,
and the command that updates it. Design: `.design/engine/catalog.md`,
`.design/stack-catalog.md`.

## Requirements

### Requirement: Every version pinned

Every tool, library, image and action version used by a module SHALL be an
exact version from the catalog; a floating version such as `latest` or a
range MUST be refused. A file that declares versions in a format the check
cannot read MUST be refused as well.

#### Scenario: Floating version

- **WHEN** a module source contains a dependency with a range or `latest`
- **THEN** the catalog check fails and names the module, file and dependency

#### Scenario: Version differs from catalog

- **WHEN** a module source pins a version different from the catalog's
- **THEN** the catalog check fails and names both versions

#### Scenario: Version file the check cannot read

- **WHEN** a module contains a dependency manifest of an ecosystem the check has no reader for
- **THEN** the catalog check fails and names the file

#### Scenario: Tool that a workflow downloads

- **WHEN** a workflow of a module names the version of a tool that it downloads itself
- **THEN** the catalog check compares it with the pin of that tool

### Requirement: Tested combinations listed

The catalog SHALL list the combinations the CI matrix tests. An option counts
as tested when it is in at least one combination, is together in one
combination with every other option it can affect, and one combination is the
exact set of defaults. An option that is not
tested MUST NOT appear in the questions.

#### Scenario: Option without a combination

- **WHEN** a module is added to the catalog but to no tested combination
- **THEN** the catalog check fails and names the module

#### Scenario: Interacting pair without a combination

- **WHEN** two options can affect each other and no combination holds both
- **THEN** the catalog check fails and names the pair

#### Scenario: Defaults without a combination

- **WHEN** no combination is exactly the default of every question
- **THEN** the catalog check fails and says so

#### Scenario: Every combination composes

- **WHEN** the matrix task runs
- **THEN** it composes every possible combination of the modules without building them and names each one that fails

### Requirement: Update command

The tool's maintainers SHALL have an update command that proposes newer
versions as a diff to the catalog, and a proposed version MUST be accepted
only after the CI matrix passed with it. A new major version MUST be reported
and not proposed unless the maintainer asks for major versions.

#### Scenario: Update proposed

- **WHEN** a newer stable version of a pinned library exists
- **THEN** the update command writes a diff to the catalog and changes nothing else

#### Scenario: Prerelease ignored

- **WHEN** the newest published version is a prerelease
- **THEN** the update command does not propose it

#### Scenario: Major version held back

- **WHEN** the newest stable version has a higher major number
- **THEN** the update command names it and leaves the catalog at the newest version of the current major

### Requirement: License recorded

Each catalog entry SHALL record the license of the library or tool, and a
license outside the allow list MUST fail the catalog check unless the entry
records an accepted exception with its reason.

#### Scenario: Disallowed license

- **WHEN** an entry's license is not on the allow list and has no exception
- **THEN** the catalog check fails and names the entry

### Requirement: Lock files in step

A module that owns a whole dependency workspace SHALL carry its lock file.
For a workspace that several modules add members to, the catalog SHALL store
one lock file for each tested combination. A Go module SHALL carry its sums. The
check MUST fail when a lock file does not agree with the manifests it belongs to.

#### Scenario: Lock file out of step

- **WHEN** a module's dependency manifest and its lock file name different versions
- **THEN** the catalog check fails and names the module and the dependency

#### Scenario: Tested combination without its lock file

- **WHEN** no stored lock file agrees with the manifests of a tested combination
- **THEN** the catalog check fails and names the combination and what differs

#### Scenario: Go module without a sum

- **WHEN** a Go module needs another one at a version that its sums do not have
- **THEN** the catalog check fails and names the module and the dependency

### Requirement: Projects without a stored lock file

A set of answers that is offered and is not a tested combination of its own
SHALL be generated without a lock file. The command MUST say so before it
writes and when it is done, and the README of the project MUST say how to
create the lock file and that it is to be committed.

#### Scenario: Exact combination

- **WHEN** the answers give the same dependency manifests as a tested combination
- **THEN** the project contains that combination's lock file with the project's names, and nobody is told about a missing one

#### Scenario: Answers without a stored lock file

- **WHEN** no stored lock file agrees with the project's dependency manifests
- **THEN** the project has none, the command says so before it writes and at the end, and the README has the steps to create and commit it

### Requirement: Options held back until they are proven

An option whose proof needs a system the checks of this repository do not run
on, and that has not passed there, SHALL be held back with its reason. It MAY be
offered once that proof has passed. The checks MUST generate and test its
combinations like all others.

#### Scenario: Option held back

- **WHEN** an option is held back and is in a tested combination
- **THEN** the checks of the repository create and check that combination, and an option held back without a reason is refused

#### Scenario: What releases an option

- **WHEN** a module of an option that is proven on other systems changes a command of its workflow
- **THEN** the checks fail until the workflow that proves the option here runs the same command

### Requirement: Another version for one module

A pinned version SHALL hold for every module, unless a second pin names the one
module it is for and why. That module MUST use its own pin and every other one
the general pin.

#### Scenario: Version for one module

- **WHEN** a package is pinned for all modules and once more for one of them
- **THEN** the catalog check accepts each version only where its pin holds, and refuses a second pin without a reason or for a module that does not exist

#### Scenario: Update of a version for one module

- **WHEN** the update command finds a newer version of a package that is pinned for one module
- **THEN** it leaves that pin as it is and names it with its reason
