# Answers file Specification

## Purpose

The `scaffold.toml` input and the `.scaffold/` state stored in every
generated project. Design: `.design/engine/answers-file.md`.

## Requirements

### Requirement: One answers format

Terminal answers, `--default` and `scaffold new --answers scaffold.toml` SHALL
all produce the same answers structure, validated by the same rules.

#### Scenario: Same answers, same bytes

- **WHEN** the same answers are given once in the terminal and once as `scaffold.toml` with the same tool version
- **THEN** the two generated projects are identical byte for byte

#### Scenario: Untested answer in a file

- **WHEN** `scaffold.toml` selects an option the terminal would not offer for those answers
- **THEN** the tool exits non-zero and names the key and the allowed values

#### Scenario: Unknown key

- **WHEN** `scaffold.toml` contains a key the tool does not know
- **THEN** the tool exits non-zero and names the key

#### Scenario: Key for a question that was not asked

- **WHEN** `scaffold.toml` answers a question that the other answers make irrelevant
- **THEN** the tool exits non-zero and names the key

#### Scenario: Newer format

- **WHEN** `scaffold.toml` has a `schema` number the tool does not know
- **THEN** the tool exits non-zero and names the number it can read

### Requirement: Answers stored in the project

Every generated project SHALL contain `.scaffold/answers.toml` with the full
answers, defaults included, and the tool version and catalog version used.

#### Scenario: Regenerate from stored answers

- **WHEN** a user runs the same tool version with the project's `.scaffold/answers.toml`
- **THEN** the output equals the files the tool originally wrote

#### Scenario: Other answers for an existing project

- **WHEN** the target is a generated project and the given answers differ from its stored ones
- **THEN** the tool exits non-zero, names the keys that differ and writes nothing

### Requirement: File hashes stored

Every generated project SHALL contain `.scaffold/files.toml` listing each file
the tool wrote with its hash.

#### Scenario: Hash recorded

- **WHEN** the tool writes a file
- **THEN** `.scaffold/files.toml` lists its path and hash

### Requirement: No time or machine data

The answers and state files MUST NOT contain timestamps, user names, host
names or absolute paths; the copyright year is an answer.

#### Scenario: Year from answers

- **WHEN** a project is generated in a later year from the same answers
- **THEN** the `LICENSE` file shows the year stored in the answers

### Requirement: Names safe to write

The project name and copyright holder MUST be one line of printable text. The
short name used in packages and paths SHALL be derived from the project name
as lowercase letters, digits and single hyphens, starting with a letter, and
MUST NOT be a name Windows reserves.

#### Scenario: Vietnamese project name

- **WHEN** the project is named `Đơn hàng Việt`
- **THEN** the short name is `don-hang-viet` and the documents show the name as typed

#### Scenario: Name reserved on Windows

- **WHEN** the short name would be `con`, `nul` or another name Windows reserves
- **THEN** the tool exits non-zero and says why

#### Scenario: No short name can be derived

- **WHEN** the project name has no letter the tool can turn into a short name
- **THEN** the tool asks for a short name in the terminal, and otherwise exits non-zero and names the `slug` key

#### Scenario: Line break in a name

- **WHEN** an answers file has a project name with a line break or control character
- **THEN** the tool exits non-zero and names the key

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
