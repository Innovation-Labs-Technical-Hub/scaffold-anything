# Generation safety Specification

## Purpose

The guarantees that the tool never destroys a user's work and never leaves a
partial project. Design: `.design/engine/plan-and-apply.md`.

## Requirements

### Requirement: Write only into a safe target

The tool SHALL write a new project only into a directory that does not exist
or is empty, and MUST refuse any other directory unless it is a project the
tool generated, identified by its `.scaffold/` state.

#### Scenario: Non-empty directory refused

- **WHEN** the target directory contains a file and no `.scaffold/` state
- **THEN** the tool exits non-zero, writes nothing and names the directory

#### Scenario: New directory accepted

- **WHEN** the target directory does not exist
- **THEN** the tool creates it and writes the project

### Requirement: Plan before apply

Every change to an existing project MUST be shown as a plan listing each file
as create, unchanged, update, conflict, remove or orphan before anything
is written.

#### Scenario: Dry run

- **WHEN** the user runs a command with `--dry-run`
- **THEN** the plan is printed and no file changes

### Requirement: Never overwrite a user's change

The tool MUST NOT overwrite a file whose content differs from the hash the
tool recorded when it last wrote it.

#### Scenario: Changed file kept

- **WHEN** the user edited a generated file and the tool would change it
- **THEN** the file is left as is, the plan marks it as a conflict and the new version is written next to it with a `.scaffold-new` suffix

#### Scenario: Unchanged file updated

- **WHEN** a generated file still matches its recorded hash
- **THEN** the tool may update it

### Requirement: No partial result

The tool SHALL stage all output in a temporary directory on the same file
system and move it into place only after every step succeeded; on any failure
it MUST leave the target as it was.

#### Scenario: Failure during generation

- **WHEN** a merger fails after some files were rendered
- **THEN** the target directory is unchanged and the staging directory is removed

#### Scenario: Interrupted run

- **WHEN** the process is interrupted before the move
- **THEN** the target directory is unchanged

### Requirement: No scripts from modules

The engine MUST NOT run any program named by a module or an answers file
while generating.

#### Scenario: Manifest asks for a hook

- **WHEN** a module manifest contains a hook or script field
- **THEN** validation of the module fails
