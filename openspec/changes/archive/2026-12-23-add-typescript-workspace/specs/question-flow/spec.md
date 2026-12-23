## ADDED Requirements

### Requirement: Options that need another

An option that is of no use without another option of the same question SHALL
say so in the catalog, and an answer that holds it without the other MUST be
refused with both names.

#### Scenario: Needed option left out

- **WHEN** an answer chooses the web app without the back end it signs in at
- **THEN** the answer is refused and names both

### Requirement: Names that are fixed

A question for names whose other answers are not tested SHALL be answered with
its default without being shown.

#### Scenario: Another name than the tested one

- **WHEN** an answers file gives another name for the service
- **THEN** it is refused and names the one that is tested
