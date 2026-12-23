## MODIFIED Requirements

### Requirement: Lock files in step

A module that owns a whole dependency workspace SHALL carry its lock file.
For a workspace that several modules add members to, the catalog SHALL store
one lock file for each tested combination. The check MUST fail when a lock
file does not agree with the manifests it belongs to.

#### Scenario: Lock file out of step

- **WHEN** a module's dependency manifest and its lock file name different versions
- **THEN** the catalog check fails and names the module and the dependency

#### Scenario: Tested combination without its lock file

- **WHEN** no stored lock file agrees with the manifests of a tested combination
- **THEN** the catalog check fails and names the combination and what differs

## ADDED Requirements

### Requirement: Projects without a stored lock file

A set of answers that is offered and is not a tested combination of its own
SHALL be generated without a lock file. The command MUST say so before it
writes and when it is done, and the README of the project MUST say how to
create the lock file and that it is to be committed.

#### Scenario: Exact combination

- **WHEN** the answers give the same dependency manifests as a tested combination
- **THEN** the project contains that combination's lock file with the project's names, and nobody is told about a missing one

#### Scenario: Answers without a stored lock file

- **WHEN** no stored lock file agrees with the project's dependency manifests
- **THEN** the project has none, the command says so before it writes and at the end, and the README has the steps to create and commit it
