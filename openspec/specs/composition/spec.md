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
