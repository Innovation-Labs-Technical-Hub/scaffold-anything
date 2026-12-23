## ADDED Requirements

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
