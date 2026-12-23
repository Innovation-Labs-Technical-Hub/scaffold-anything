## MODIFIED Requirements

### Requirement: Screens of the web app in a window

The desktop app SHALL show the screens of the web app, made from the same code,
and hold everything it needs to start without a network. It MUST remember what
the screens remember, such as the chosen colors.

#### Scenario: Address of a screen

- **WHEN** the window opens the address of any screen
- **THEN** it gets the page that starts the screens, while a file that does not exist is missing and not a page

#### Scenario: Computer that calls a script something else

- **WHEN** the system has another type for a kind of file that the screens are made of
- **THEN** the shell sends the file with its right type, and a kind without one is found by the tests

#### Scenario: Colors chosen in the window

- **WHEN** a user chooses colors, closes the app and opens it again
- **THEN** the app shows itself in them

#### Scenario: Start of another app

- **WHEN** the screens are made without the start of the desktop app
- **THEN** a test fails, because they would forget what was chosen

## ADDED Requirements

### Requirement: Sandbox of the web view

The app SHALL leave the sandbox of the web view on. Where a system lets only a
known program have one, the project SHALL have a command that prints what makes
this program known, and MUST NOT change the system by itself.

#### Scenario: System that refuses the sandbox

- **WHEN** the app starts on a system that does not let it have the sandbox
- **THEN** it opens no window, and says why and where the way out is written

#### Scenario: Profile for the program

- **WHEN** a developer asks for the profile, for the programs made here or for one at another place
- **THEN** the command prints one that names those programs only and allows only what the sandbox needs
