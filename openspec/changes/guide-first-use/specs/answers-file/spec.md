## ADDED Requirements

### Requirement: The answers file is documented

`scaffold new --help` SHALL say that an answers file is TOML, that it has to hold
`schema = 1`, and that what is left out takes its default. The documented
commands and answers files of the README SHALL be accepted as written.

#### Scenario: Each offered combination from the README

- **WHEN** each command of the README is run with the answers file the README gives for it
- **THEN** it creates the project, and `scaffold doctor` finds it in order

#### Scenario: Format in the help

- **WHEN** a user runs `scaffold new --help`
- **THEN** it shows an answers file that the command accepts
