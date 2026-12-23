## MODIFIED Requirements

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

### Requirement: Options held back until they are proven

An option whose proof needs a system the checks of this repository do not run
on SHALL be held back with its reason. The checks MUST generate and test its
combinations like all others.

#### Scenario: Option held back

- **WHEN** an option is held back and is in a tested combination
- **THEN** the checks of the repository create and check that combination, and an option held back without a reason is refused

#### Scenario: What releases an option

- **WHEN** a module of an option that is held back changes a command of its workflow
- **THEN** the checks fail until the workflow that proves the option here runs the same command
