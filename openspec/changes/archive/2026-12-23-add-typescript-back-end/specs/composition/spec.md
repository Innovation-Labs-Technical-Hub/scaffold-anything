## MODIFIED Requirements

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
