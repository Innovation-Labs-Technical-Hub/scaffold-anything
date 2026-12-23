# wails-desktop Specification

## Purpose

What the generated desktop app shows, where it keeps the session of its user,
and what its parts may reach.

## Requirements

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

### Requirement: Session in the store of the system

The shell SHALL keep the session in the store that the system has for secrets,
and nowhere else. The pages MUST never see it.

#### Scenario: Session hidden from the pages

- **WHEN** the service answers a sign-in with a session
- **THEN** the shell keeps it in the store, sends it with later requests, and the page gets the answer without it

#### Scenario: Signing out of the desktop app

- **WHEN** the service ends the session
- **THEN** nothing of it is left in the store or in the shell

#### Scenario: System without a store

- **WHEN** the store cannot be used
- **THEN** the session lasts until the app is closed, a warning says so, and it is not written anywhere

#### Scenario: Address without encryption

- **WHEN** the app is made for the address of a web app that is not https and not on the same computer
- **THEN** it does not start, and says what is wrong

### Requirement: Window that reaches one service

The window SHALL reach the service through the shell and nothing else: no other
website, and no function of the system. Every request MUST name the app and no
website.

#### Scenario: Request from the window

- **WHEN** a page sends a request to the service
- **THEN** the shell passes it on with the name of the app and the session, and without the address, the cookies and the other headers of the page

#### Scenario: Script that somebody brought in

- **WHEN** a script that is not part of the app gets into a page, or a page asks another website
- **THEN** the policy of the page does not let it

#### Scenario: Page that calls the system

- **WHEN** a page asks for what Wails offers to pages
- **THEN** it gets no answer from Wails

### Requirement: Thin shell

The shell SHALL hold no rules of the business. The checks of the project MUST
keep Wails and the store of the system in one place each, keep the shell from
writing files, and keep the apps of a project apart from each other. They MUST
see every file of the shell, for each system the app is made for.

#### Scenario: Wails outside the entry point

- **WHEN** a package of the shell imports Wails, or a package other than the one for it imports the library of the store or what that stands on
- **THEN** the lint fails and says where it belongs

#### Scenario: File for another system

- **WHEN** a file that only one system or only the finished program uses breaks a rule, or no program uses it
- **THEN** the lint fails on every system

#### Scenario: Shell that writes a file

- **WHEN** a package of the shell writes a file
- **THEN** the lint fails and says where a secret belongs

#### Scenario: App that imports another app

- **WHEN** a file of the desktop app imports a file of the web app, or the other way around
- **THEN** the boundary check fails and names the rule

### Requirement: Desktop app in the check of the project

The check of a project with a desktop app SHALL include the lint and the tests of
its Go code. It MUST pass on a machine without the libraries a window needs.

#### Scenario: Fresh project with a desktop app

- **WHEN** a project with a desktop app has just been created and installed
- **THEN** its own check passes, and makes the screens for the window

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

### Requirement: Window that answers its own pages only

The shell SHALL pass a request on only when a page of the app sent it. A website
that gets into the window MUST NOT change anything with the session of the user.

#### Scenario: Website in the window

- **WHEN** a website in the window sends a request to the shell, with or without its name
- **THEN** the shell refuses every change and every request that names the website, and the service hears nothing of them

#### Scenario: Website that signs somebody in

- **WHEN** a website in the window opens a link that begins a session, such as one from a mail of its own
- **THEN** the shell keeps the session it has, and a session begins only with a change that the app sent

#### Scenario: Website that shows the app

- **WHEN** a website in the window puts the app into a frame
- **THEN** the screens do not start

#### Scenario: Answer opened as a page

- **WHEN** the window opens the address of an answer of the service
- **THEN** the policy of that answer lets nothing in it run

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
