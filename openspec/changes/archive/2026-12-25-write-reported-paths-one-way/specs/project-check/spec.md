## ADDED Requirements

### Requirement: One kind of separator

`scaffold doctor` SHALL write each path it reports with one kind of separator,
and a path inside the project with `/` on every platform.

#### Scenario: Paths written one way

- **WHEN** it reports a file inside the project on Windows
- **THEN** the path holds only `/`
