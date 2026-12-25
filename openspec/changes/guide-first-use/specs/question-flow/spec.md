## ADDED Requirements

### Requirement: Held-back answers are all named

When answers hold options that are held back, the refusal MUST name every one of
them with its key, say that it is not offered yet, and give the reason the
catalog records.

#### Scenario: One held-back option

- **WHEN** an answers file chooses one option that is held back
- **THEN** the refusal names it, says that it is not offered yet and why, and nothing is written

#### Scenario: Several held-back options

- **WHEN** an answers file chooses two options that are held back
- **THEN** the refusal names both
