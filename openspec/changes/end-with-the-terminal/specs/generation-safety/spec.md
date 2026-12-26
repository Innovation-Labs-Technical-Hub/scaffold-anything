## ADDED Requirements

### Requirement: End with the terminal

A run SHALL end within a few seconds after its terminal is gone or it is told to
end, whatever it waits for and whether or not a signal reaches it. What it
leaves MUST be what a stopped run leaves: nothing of a new project, unless that
is complete, and an existing project as it was or up to date.

#### Scenario: Terminal closed at a question

- **WHEN** the terminal is closed while a question is open
- **THEN** the command ends with the exit code of a stopped run, and nothing was created

#### Scenario: Terminal closed between two questions

- **WHEN** the terminal is closed right after an answer, before the next question is open
- **THEN** the command ends with the exit code of a stopped run, whether or not the signal about it arrives, and nothing was created

#### Scenario: Terminal closed without a signal

- **WHEN** the terminal is closed at a question, and the process that started the command keeps the signal about it to itself
- **THEN** the command ends as well

#### Scenario: Told to end in the middle of a key

- **WHEN** the command got only the beginning of what a key sends, and is told to end
- **THEN** it ends, and the terminal is in its normal mode

#### Scenario: Terminal closed while writing

- **WHEN** the terminal is closed while files are written
- **THEN** a new project is absent or complete, an existing one is as it was or up to date, and no staging directory is left
