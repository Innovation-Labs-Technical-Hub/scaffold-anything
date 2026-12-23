# Generated baseline Specification

## Purpose

What every generated project contains regardless of stack: documentation,
principles, agent files, OpenSpec and containers. Design:
`.design/generated-layout.md`, `.design/agent-files.md`.

## Requirements

### Requirement: Fixed top-level layout

Every generated project SHALL use the top-level layout `apps/`, `services/`,
`libs/core/`, `libs/utils/`, `contracts/`, `infra/docker/`,
`infra/terraform/`, `.principles/`, `.design/` and `openspec/`, omitting
directories for platforms that were not chosen.

#### Scenario: Back end only

- **WHEN** the user chooses only a back end
- **THEN** the project has `services/` and no `apps/`

### Requirement: Documentation

Every generated project SHALL contain a `README.md` at the root and in each
app and service, explaining how to install, run, test and build it.

#### Scenario: Service README

- **WHEN** a project with a service named `api` is generated
- **THEN** `services/api/README.md` exists and names the commands to run and test it

### Requirement: Principles and design

Every generated project SHALL contain `.principles/` with the rules of each
selected module and `.design/` with a record of the answers chosen.

#### Scenario: Principles from modules

- **WHEN** a selected module provides principles
- **THEN** they appear in `.principles/` with how each is checked

### Requirement: Agent files from one source

Every generated project SHALL contain `AGENTS.md` with all agent
instructions, `CLAUDE.md` containing only an import of `AGENTS.md`, skills in
`.agents/skills/`, a generated copy in `.claude/skills/`, and a command that
fails when the copy differs from the source.

#### Scenario: Drift detected

- **WHEN** a user edits a skill in `.agents/skills/` without syncing
- **THEN** the project's agent check fails and names the skill

### Requirement: OpenSpec initialised

Every generated project SHALL contain an initialised `openspec/` directory
with a pinned OpenSpec version, and its strict validation MUST pass.

#### Scenario: Validation passes

- **WHEN** a fresh project runs OpenSpec strict validation
- **THEN** it exits with success

### Requirement: Containers

Every app and service SHALL have a `Dockerfile`, and the project SHALL have a
root `compose.yaml` that includes one compose file per module and starts the
development stack.

#### Scenario: Compose includes

- **WHEN** a project with a back end and a database is generated
- **THEN** `compose.yaml` includes the files for both from `infra/docker/compose/`

### Requirement: Independent of the tool

A generated project MUST NOT depend on the `scaffold` binary to install,
build, test or run.

#### Scenario: Tool absent

- **WHEN** the `scaffold` binary is not installed
- **THEN** the project's own install, build and test commands succeed

### Requirement: Notices

Every generated project SHALL contain a `LICENSE` for the license the user
chose and a `THIRD_PARTY_NOTICES.md` with the notices of every reused part
from the selected modules.

#### Scenario: Derived module selected

- **WHEN** a selected module contains files derived from third-party work
- **THEN** its notice appears in `THIRD_PARTY_NOTICES.md`
