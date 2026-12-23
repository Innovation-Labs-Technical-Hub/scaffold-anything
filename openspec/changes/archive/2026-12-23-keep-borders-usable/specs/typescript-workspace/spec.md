## MODIFIED Requirements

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
