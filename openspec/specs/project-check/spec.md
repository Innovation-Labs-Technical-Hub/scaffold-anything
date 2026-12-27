# Project check Specification

## Purpose

What `scaffold doctor` tells about a generated project, without changing it.
Design: `.design/engine/plan-and-apply.md`, `.design/agent-files.md`.

## Requirements

### Requirement: Doctor reports and changes nothing

`scaffold doctor` SHALL check the recorded state and the agent files of a
generated project, print what it found with what to do about it, and MUST NOT
change any file. It SHALL exit non-zero only when something needs attention;
files the user edited are listed but are not a problem.

#### Scenario: Healthy project

- **WHEN** the user runs `scaffold doctor` in a fresh project
- **THEN** it says that everything is in order and exits with success

#### Scenario: Edited and deleted files listed

- **WHEN** the user edited one generated file and deleted another
- **THEN** both are listed as changed by the user and the exit code is success

#### Scenario: Agent files out of step

- **WHEN** a skill copy differs from its source
- **THEN** it names the file and the project's own command that repairs it, and exits non-zero

#### Scenario: Interrupted run found

- **WHEN** an earlier run on the project was killed while writing
- **THEN** it says so, says how to restore the files, and exits non-zero

#### Scenario: Not a generated project

- **WHEN** the directory has no `.scaffold/` state
- **THEN** it exits non-zero and says so

### Requirement: One kind of separator

`scaffold doctor` SHALL write each path with one kind of separator, and what
lies in the project from the project directory, with `/` on every platform.
Another path SHALL use `/` when relative, and on Windows `\` when it starts with
a drive, a share or a separator. An argument that the command line parser
refuses is quoted as typed, and text quoted from a damaged record keeps its
separators.

#### Scenario: Paths written one way

- **WHEN** it reports a file inside the project on Windows
- **THEN** the path holds only `/`

#### Scenario: Directory typed with both separators

- **WHEN** it is run on Windows for a directory typed as `sub/.\demo`
- **THEN** it writes the directory as `sub/demo`, also in a command it says to run

#### Scenario: Directory given in full

- **WHEN** it is run on Windows for a full path, with or without the `\\?\` prefix
- **THEN** the directory it writes holds only `\` and does not start with `\\?\`

#### Scenario: Refused name

- **WHEN** it is run on Windows for a name that Windows would read otherwise, typed as `C:./demo`
- **THEN** it writes the name as `C:.\demo`

#### Scenario: Refused argument

- **WHEN** the command line parser refuses an argument, such as a second directory `extra/a\b`
- **THEN** the argument is quoted as typed

#### Scenario: Damaged record

- **WHEN** what was recorded in the project cannot be used
- **THEN** it names the file as `.scaffold/files.toml` or `.scaffold/answers.toml`

#### Scenario: Path quoted from a damaged record

- **WHEN** the record holds a path with both separators that it cannot use
- **THEN** the quote of that path keeps both

#### Scenario: Error that names a file of the project

- **WHEN** a file or directory of the project stops the check
- **THEN** the error names it from the project directory, with `/`

#### Scenario: Command for a directory with a space

- **WHEN** it says to run a command for a directory whose path holds a space
- **THEN** the command holds the path in double quotes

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
