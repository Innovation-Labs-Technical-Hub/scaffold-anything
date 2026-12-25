# Generated baseline Specification

## Purpose

What every generated project contains regardless of stack: documentation,
principles, agent files, OpenSpec and containers. Design:
`.design/generated-layout.md`, `.design/agent-files.md`.

## Requirements

### Requirement: Fixed top-level layout

Every generated project SHALL use the top-level layout `apps/`, `services/`,
`libs/core/`, `libs/utils/`, `contracts/`, `infra/docker/`,
`infra/terraform/`, `tools/`, `.principles/`, `.design/` and `openspec/`,
omitting `apps/` and `services/` when no platform needs them. Libraries SHALL
sit one level deeper, in a directory named for their ecosystem.

#### Scenario: Back end only

- **WHEN** the user chooses only a back end
- **THEN** the project has `services/` and no `apps/`

#### Scenario: Baseline only

- **WHEN** no platform is chosen
- **THEN** the project has neither `apps/` nor `services/`, and every other directory explains what belongs in it

#### Scenario: Library of a single ecosystem

- **WHEN** a project has one ecosystem and a shared library
- **THEN** the library is in `libs/core/<ecosystem>/`

### Requirement: Documentation

Every generated project SHALL contain a `README.md` at the root and in each
app and service, explaining how to install, run, test and build it. The
documents MUST name only files and commands that exist in the project.

#### Scenario: Service README

- **WHEN** a project with a service named `api` is generated
- **THEN** `services/api/README.md` exists and names the commands to run and test it

#### Scenario: Documents are truthful

- **WHEN** a project is generated
- **THEN** every relative link in its documents leads to a file, and every command they name is defined in the project

### Requirement: Principles and design

Every generated project SHALL contain `.principles/` with the rules of each
selected module and `.design/` with a record of the answers chosen.

#### Scenario: Principles from modules

- **WHEN** a selected module provides principles
- **THEN** they appear in `.principles/` with how each is checked

#### Scenario: Record of the answers

- **WHEN** a project is generated
- **THEN** `.design/` holds a decision record that lists every answer chosen

### Requirement: Agent files from one source

Every generated project SHALL contain `AGENTS.md` with all agent
instructions, `CLAUDE.md` containing only an import of `AGENTS.md`, skills in
`.agents/skills/`, a generated copy in `.claude/skills/`, and a command that
fails when the copy differs from the source. The command MUST run without the
`scaffold` binary.

#### Scenario: Drift detected

- **WHEN** a user edits a skill in `.agents/skills/` without syncing
- **THEN** the project's agent check fails and names the skill

#### Scenario: Every rule can fail

- **WHEN** any single rule of the agent check is broken on purpose
- **THEN** the project's agent check fails and names the file

#### Scenario: Link among the copies

- **WHEN** a symbolic link stands where the sync of the agent files writes or removes a file
- **THEN** check and sync fail and name the link, and nothing is changed behind it

### Requirement: OpenSpec initialised

Every generated project SHALL contain an initialised `openspec/` directory
with a pinned OpenSpec version and at least one spec, and its strict
validation MUST pass.

#### Scenario: Validation passes

- **WHEN** a fresh project runs OpenSpec strict validation
- **THEN** it exits with success and has validated at least one spec

### Requirement: Containers

Every app and service SHALL have a `Dockerfile`, and the project SHALL have a
root `compose.yaml` that includes one compose file per module and starts the
development stack.

#### Scenario: Compose includes

- **WHEN** a project with a back end and a database is generated
- **THEN** `compose.yaml` includes the files for both from `infra/docker/compose/`

#### Scenario: Nothing to run yet

- **WHEN** a project has no service
- **THEN** `compose.yaml` is valid and the README does not tell the user to start it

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

### Requirement: A blocked install script is explained

The README of a project whose `bun install` blocks a postinstall SHALL say that
this is expected and name the package.

#### Scenario: Project with a web app

- **WHEN** a project with a web app is generated
- **THEN** its README says that `bun install` blocks the postinstall of `@astryxdesign/core`

#### Scenario: Project without a web app

- **WHEN** a project without a web app is generated
- **THEN** its README says nothing about a blocked postinstall

#### Scenario: Project with a mobile app

- **WHEN** a project with a mobile app is generated
- **THEN** its README also names `@parcel/watcher`
