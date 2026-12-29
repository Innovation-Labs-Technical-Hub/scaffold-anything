## ADDED Requirements

### Requirement: The flow starts against a server that answers the emulator

A workflow that runs the flow on an emulator of Android SHALL start it only once
the server that gives the app its code answers the emulator's address. Otherwise
it MUST fail within a time limit and say whether the server refused that
address, ended, or did not answer. A check of the server that has to be switched
off for the emulator MUST be off for the run of the flow only.

#### Scenario: Server that answers the emulator

- **WHEN** the server answers the emulator's address, at once or after a while
- **THEN** the flow runs

#### Scenario: Server that refuses the emulator

- **WHEN** the server answers the emulator's address with 403
- **THEN** the step fails, says that the server refuses the emulator, and runs no flow

#### Scenario: Server that ends before it answers

- **WHEN** the server ends before it has answered
- **THEN** the step fails, says that the server ended, and runs no flow

#### Scenario: Server that never answers

- **WHEN** the server does not answer within the time limit
- **THEN** the step fails, says that there was no answer, and runs no flow

#### Scenario: Server checked everywhere else

- **WHEN** the workflows and the scripts of the app are read
- **THEN** only the step that runs the flow switches the check of the server off
