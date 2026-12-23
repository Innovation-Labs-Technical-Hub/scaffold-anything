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

### Requirement: Answers stored in the project

Every generated project SHALL contain `.scaffold/answers.toml` with the full
answers, defaults included, and the tool version and catalog version used.

#### Scenario: Regenerate from stored answers

- **WHEN** a user runs the same tool version with the project's `.scaffold/answers.toml`
- **THEN** the output equals the files the tool originally wrote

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
