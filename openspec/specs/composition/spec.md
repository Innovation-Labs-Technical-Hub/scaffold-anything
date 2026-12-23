# Composition Specification

## Purpose

How the engine turns answers into an ordered set of modules and one file
tree. Design: `.design/engine/composition.md`, `.design/engine/merging.md`.

## Requirements

### Requirement: Answers select modules

The engine SHALL map validated answers to a set of modules through the module
manifests, adding every module a selected module requires.

#### Scenario: Required module added

- **WHEN** a selected module requires another module
- **THEN** the composed set contains both

#### Scenario: Conflicting modules refused

- **WHEN** the answers select two modules that declare a conflict
- **THEN** composition fails, names both modules and writes nothing

### Requirement: Stable order

The composed modules MUST be ordered by layer and then by id, so the same
answers always give the same order.

#### Scenario: Order independent of input order

- **WHEN** the same answers are given with their keys in a different order
- **THEN** the composed module order is identical

### Requirement: Shared files merged by structure

When several modules contribute to the same file, the engine SHALL merge the
contributions with the merger for the file's format, and MUST fail when the
format has no merger.

#### Scenario: JSON manifests merged

- **WHEN** two modules contribute dependencies to the same `package.json`
- **THEN** the result contains both sets of dependencies in a stable order and parses as JSON

#### Scenario: Format without a merger

- **WHEN** two modules contribute to a file whose format has no merger
- **THEN** composition fails and names the file and both modules

#### Scenario: Conflicting scalar values

- **WHEN** two modules set the same key to different values in a shared file
- **THEN** composition fails and names the key and both modules

### Requirement: Exclusive files

A file that is not declared as shared MUST be written by one module only.

#### Scenario: Two modules write one file

- **WHEN** two modules provide the same path without declaring it shared
- **THEN** composition fails and names the path and both modules

### Requirement: Sample identity replaced

The engine SHALL replace every spelling of the sample identity in contents and
paths with the project's spellings, longest first, and MUST fail when any
sample spelling remains in the output.

#### Scenario: Leftover spelling

- **WHEN** a module file contains a sample spelling not covered by the rename table
- **THEN** generation fails and names the file and line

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

The project's display name SHALL be written only into prose files and, escaped,
into the strings of JSON files, and the copyright holder only into prose files.
A module that uses them in another file that a program parses MUST be refused.

#### Scenario: Display name in a JSON file

- **WHEN** a module uses the sample display name in a JSON file and the user's name for the project has quotes
- **THEN** the file is valid JSON and holds exactly that name

#### Scenario: Display name in a structured file

- **WHEN** a module uses the sample display name in a TOML, YAML or source file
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

### Requirement: Documents that read as one

Documents several modules contribute to SHALL read as if one author wrote
them: sections come in the order the first module gives, and tables with the
same columns that meet become one table.

#### Scenario: Tables that meet

- **WHEN** two modules contribute a table with the same columns to the same section
- **THEN** the document has one table with the rows of both

#### Scenario: Place for a section

- **WHEN** a module names a section without text for it
- **THEN** a later contribution appears there, and without one the section is left out
