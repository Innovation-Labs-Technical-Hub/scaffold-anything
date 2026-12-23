## ADDED Requirements

### Requirement: Placement per named service

A module whose place contains a service name SHALL be placed once for each
service that selected it, each time with that service's spellings.

#### Scenario: Two services from one module

- **WHEN** the answers name two services that use the same module
- **THEN** the project contains both directories, each with its own name in contents and paths

### Requirement: Portable paths

Every path the engine produces MUST be valid on Linux, macOS and Windows and
MUST stay inside the project.

#### Scenario: Path not valid on Windows

- **WHEN** a module file has a path that Windows reserves or cannot store
- **THEN** composition fails and names the path and the reason

#### Scenario: Paths that differ only in case

- **WHEN** two output paths differ only in upper and lower case
- **THEN** composition fails and names both paths

### Requirement: Names stay text

The project's display name and copyright holder SHALL be written only into
prose files. A module that uses them in a file that a program parses MUST be
refused.

#### Scenario: Display name in a structured file

- **WHEN** a module uses the sample display name in a JSON, TOML or YAML file
- **THEN** generation fails and names the file and line

#### Scenario: Project named like the sample

- **WHEN** the user's project name contains the sample identity
- **THEN** generation succeeds and the name appears exactly as given

### Requirement: Modules validated before use

The engine SHALL validate every module before composing and MUST report every
problem with the module and the file it is in.

#### Scenario: Placeholder in a module file

- **WHEN** a module file contains a template placeholder instead of the sample identity
- **THEN** validation fails and names the file and line

#### Scenario: Required module missing

- **WHEN** a module requires a module that does not exist
- **THEN** validation fails and names both modules
