# Catalog Specification

## Purpose

The single place where versions, modules and tested combinations are pinned,
and the command that updates it. Design: `.design/engine/catalog.md`,
`.design/stack-catalog.md`.

## Requirements

### Requirement: Every version pinned

Every tool, library, image and action version used by a module SHALL be an
exact version from the catalog; a floating version such as `latest` or a
range MUST be refused.

#### Scenario: Floating version

- **WHEN** a module source contains a dependency with a range or `latest`
- **THEN** the catalog check fails and names the module, file and dependency

#### Scenario: Version differs from catalog

- **WHEN** a module source pins a version different from the catalog's
- **THEN** the catalog check fails and names both versions

### Requirement: Tested combinations listed

The catalog SHALL list the combinations the CI matrix tests, and an option
MUST NOT appear in the questions unless it appears in at least one tested
combination.

#### Scenario: Option without a combination

- **WHEN** a module is added to the catalog but to no tested combination
- **THEN** the catalog check fails and names the module

### Requirement: Update command

The tool's maintainers SHALL have an update command that proposes newer
versions as a diff to the catalog, and a proposed version MUST be accepted
only after the CI matrix passed with it.

#### Scenario: Update proposed

- **WHEN** a newer stable version of a pinned library exists
- **THEN** the update command writes a diff to the catalog and changes nothing else

#### Scenario: Prerelease ignored

- **WHEN** the newest published version is a prerelease
- **THEN** the update command does not propose it

### Requirement: License recorded

Each catalog entry SHALL record the license of the library or tool, and a
license outside the allow list MUST fail the catalog check unless the entry
records an accepted exception with its reason.

#### Scenario: Disallowed license

- **WHEN** an entry's license is not on the allow list and has no exception
- **THEN** the catalog check fails and names the entry
