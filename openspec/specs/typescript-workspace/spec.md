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
state, the network, and declarations of things it did not import. It MUST read
every file of a module that can run, and hold for the contract and the kernel
too, which a module may import.

#### Scenario: Syntax that leaves a module

- **WHEN** a file of a module uses one of these
- **THEN** the lint fails and gives the reason

#### Scenario: Silenced check in a module

- **WHEN** a file of a module has a comment that silences a check
- **THEN** the lint fails and names the line

#### Scenario: File the checks would not read

- **WHEN** a module has a file or a setting that some check passes over
- **THEN** the lint fails and names the file

#### Scenario: Network handed on

- **WHEN** the contract or the kernel uses the network or a global object
- **THEN** the lint fails and gives the reason

#### Scenario: Document in a module

- **WHEN** a module has a document, a snapshot of its tests, or a test that expects a type error
- **THEN** the lint passes

### Requirement: Borders between parts

The project SHALL refuse imports that cross a border: from one module into
the files of another, from a module or an app to the raw database, and from
the domain of a module to anything outside it but the kernel. A border MUST
hold also for an import that goes through another file.

#### Scenario: Import into another module

- **WHEN** a module imports a file of another module that is not its public entry
- **THEN** the boundary check fails and names the rule and both files

#### Scenario: Raw database in a module

- **WHEN** a module imports the database driver, the query builder or the service side of the database library
- **THEN** the boundary check fails and names the rule

#### Scenario: Domain that knows an adapter

- **WHEN** the domain of a module imports a library or an adapter
- **THEN** the boundary check fails and names the rule

#### Scenario: Way around through another file

- **WHEN** the contract, the kernel or a file outside the parts of the project hands on what a module or an app may not import
- **THEN** the boundary check fails and names the rule

### Requirement: Services follow changes in development

While `bun run dev` runs, a service SHALL restart when a file it has imported
changes, its own or one of a library in `libs/`. This MUST hold on Linux, macOS
and Windows.

#### Scenario: Library changed in development

- **WHEN** a file that a service has imported from a library in `libs/` changes while `bun run dev` runs
- **THEN** the service restarts and runs the changed file
