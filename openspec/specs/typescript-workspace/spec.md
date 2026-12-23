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
