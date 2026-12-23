# Repository checks Specification

## Purpose

What the check command of this repository guarantees to the people and coding
agents who work in it.

## Requirements

### Requirement: One command runs every check

The repository SHALL have one command that runs every check, and it MUST exit
with failure when any of them fails.

#### Scenario: One check fails

- **WHEN** one check fails
- **THEN** the command exits with failure and shows what failed

### Requirement: Agent files have one source

`AGENTS.md` and `.agents/skills/` SHALL be the only source of agent
instructions. `CLAUDE.md` MUST only import `AGENTS.md`, and `.claude/skills/`
MUST be an exact copy of `.agents/skills/`.

#### Scenario: Skill changed without a sync

- **WHEN** a file in `.agents/skills/` changes and the copy does not
- **THEN** the check fails, names the file and names the command that repairs it

#### Scenario: Instructions written into CLAUDE.md

- **WHEN** `CLAUDE.md` holds anything but the import
- **THEN** the check fails and says where instructions belong

### Requirement: Specs are valid

Every spec and proposed change SHALL pass strict validation with the pinned
OpenSpec version.

#### Scenario: Requirement without a scenario

- **WHEN** a requirement has no scenario
- **THEN** the check fails and names the spec
