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

`scaffold doctor` SHALL write each path it reports with one kind of separator,
and a path inside the project with `/` on every platform.

#### Scenario: Paths written one way

- **WHEN** it reports a file inside the project on Windows
- **THEN** the path holds only `/`
