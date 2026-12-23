## ADDED Requirements

### Requirement: Program proven on each system

The project SHALL have a command that opens the finished program and waits until
its screens ask the service who is signed in. It MUST run that on Linux, macOS and
Windows when the app changed on the main branch, and keep the programs.

#### Scenario: Program that opens

- **WHEN** the program shows its screens
- **THEN** the command ends with success once a request of the screens arrived with the name of the app

#### Scenario: Program that does not open

- **WHEN** the program ends before its screens asked for anything
- **THEN** the command fails and says how the program ended
