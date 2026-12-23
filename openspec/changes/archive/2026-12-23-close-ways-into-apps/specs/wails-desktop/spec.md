## ADDED Requirements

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

## MODIFIED Requirements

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
