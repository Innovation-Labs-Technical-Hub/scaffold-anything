## ADDED Requirements

### Requirement: Stored answers are not changed

The tool MUST bring a project up to date only from the answers it stored in it
itself. When `.scaffold/answers.toml` holds other answers, or names another
generator, `scaffold new` SHALL refuse before it writes or deletes anything. The
form of the file is the user's: comments, line endings and formatting MUST NOT
lead to a refusal, whichever version of the tool wrote the file.

#### Scenario: Edited answers of a project

- **WHEN** the user changed an answer in `.scaffold/answers.toml` and runs `scaffold new` on that project
- **THEN** it exits non-zero, no file changed, and it names the file and says to put the answers back or to create another project

#### Scenario: Answers that cannot be read any more

- **WHEN** an edit left `.scaffold/answers.toml` with a mistake, and the user runs `scaffold new` on that project
- **THEN** it exits non-zero, no file changed, and it names the file and the mistake

#### Scenario: Same answers in another form

- **WHEN** `.scaffold/answers.toml` got comments, other line endings or another format, and holds the same answers
- **THEN** `scaffold new` brings the project up to date, keeps that file as it is and writes no second one next to it

#### Scenario: Untouched answers of a project

- **WHEN** nobody edited `.scaffold/answers.toml` and the project is not up to date with it
- **THEN** `scaffold new` brings the project up to date
