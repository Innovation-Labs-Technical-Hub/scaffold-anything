# typescript-workspace Specification

## Purpose

What the TypeScript part of a generated project checks, and how it keeps the
borders of its modules.

## Requirements

### Requirement: One check for the workspace

A project with TypeScript code SHALL have one command that checks its format,
its lint rules, its import boundaries, its types, its tests and its builds, and
a fresh project MUST pass it.

#### Scenario: Fresh project passes

- **WHEN** a tested combination is generated, installed from its lock file and checked
- **THEN** every part of the check passes, without the `scaffold` command

### Requirement: Modules reach for nothing

The lint of the project SHALL refuse syntax and global objects a module could
use to go around its borders: dynamic imports, code made from text, global
state, the network, and declarations of things it did not import.

#### Scenario: Syntax that leaves a module

- **WHEN** a file of a module uses one of these
- **THEN** the lint fails and gives the reason

#### Scenario: Silenced check in a module

- **WHEN** a file of a module has a comment that silences a check
- **THEN** the lint fails and names the line

### Requirement: Borders between parts

The project SHALL refuse imports that cross a border: from one module into
the files of another, from a module or an app to the raw database, and from
the domain of a module to anything outside it but the kernel.

#### Scenario: Import into another module

- **WHEN** a module imports a file of another module that is not its public entry
- **THEN** the boundary check fails and names the rule and both files

#### Scenario: Raw database in a module

- **WHEN** a module imports the database driver, the query builder or the service side of the database library
- **THEN** the boundary check fails and names the rule

#### Scenario: Domain that knows an adapter

- **WHEN** the domain of a module imports a library or an adapter
- **THEN** the boundary check fails and names the rule
