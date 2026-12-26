## ADDED Requirements

### Requirement: Edited answers stand apart

`scaffold doctor` SHALL report changed answers in `.scaffold/answers.toml` as
something that needs attention, because `scaffold new` refuses such a project,
and MUST NOT call the project in order. An edit that only changes the form of that
file is an edit like others.

#### Scenario: Edited answers need attention

- **WHEN** the user changed an answer in `.scaffold/answers.toml` and edited another generated file
- **THEN** the answers are listed apart, with what `scaffold new` does about them, the project is not called in order, and the exit code is non-zero

#### Scenario: Answers in another form

- **WHEN** `.scaffold/answers.toml` was formatted and holds the same answers
- **THEN** it is listed with the edits that are fine, the project is in order, and the exit code is success
