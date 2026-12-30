# typescript-web Specification

## Purpose

What the generated web app does for its users, and what it may reach.

## Requirements

### Requirement: Accounts in the web app

The web app SHALL let somebody create an account, confirm their address, sign
in, replace a forgotten password and sign out. It SHALL lead a visitor without
a session from any other page to the sign-in, and back to that page after it.

#### Scenario: From sign-up to work

- **WHEN** somebody signs up, follows the link in the mail, stores something and signs out
- **THEN** the page they were on asks for the sign-in, and shows what they stored after it

#### Scenario: Forgotten password

- **WHEN** a user follows the link of the mail for a new password and chooses one
- **THEN** they can sign in with it

### Requirement: One origin for the browser

The browser SHALL reach the API through the web app only. The web app MUST tell
the service the address of the client as it knows it, and MUST NOT pass on what
a client says about its own address.

#### Scenario: Address made up by a client

- **WHEN** a request carries the header in which the service expects the address
- **THEN** the service gets the address of the connection instead

### Requirement: No detour to another website

After the sign-in the web app SHALL lead only to a page of its own, whatever
the address of the sign-in page says.

#### Scenario: Sign-in link that leads elsewhere

- **WHEN** the address of the sign-in page names another website as the next page, also in a form that only browsers read so
- **THEN** the user gets to the start page of the app

### Requirement: Passwords stay out of addresses

A form of the web app MUST NOT send its fields as part of an address, also not
before the page can react.

#### Scenario: Form used too early

- **WHEN** the page is shown, and its code has not run yet
- **THEN** the fields cannot be used, and the form would not put them into an address

### Requirement: Borders of the web app

The boundary check of the project SHALL refuse an import from the web app to
the database or to anything of a service but its contract, from one feature
to another, and from shared code to a feature. The lint MUST refuse a request
or a store of the browser past the files that are for them.

#### Scenario: App that reaches into the service

- **WHEN** a file of the app imports the database library or a module of the service
- **THEN** the boundary check fails and names the rule

#### Scenario: Feature that reaches into another one

- **WHEN** a feature imports another feature, a page imports a file of a feature that is not its public entry, or shared code imports a feature
- **THEN** the boundary check fails and names the rule

#### Scenario: Page that sends a request itself

- **WHEN** a feature, a component, a page or shared code sends a request, or keeps something in a store of the browser, directly or through a global object
- **THEN** the lint fails and says what to use

### Requirement: Nothing is lost while a page loads

A control that needs the scripts of the page SHALL be shown as not usable
until they have started.

#### Scenario: Button pressed too early

- **WHEN** a page with buttons is shown and its scripts have not started
- **THEN** the buttons are disabled, and work as soon as they are not

### Requirement: Browser tests clean up

The browser tests of the project SHALL start the API and the web app when they
do not run, and SHALL end what they started. They MUST NOT end what ran before.

#### Scenario: End of the browser tests

- **WHEN** the browser tests end by success, by failure or by Ctrl-C
- **THEN** the servers they started have ended, and servers that ran before still run

### Requirement: Sign-out that is true

The app SHALL tell a user who wants to sign out whether that worked.

#### Scenario: Sign-out that fails

- **WHEN** a user signs out and the service does not answer
- **THEN** the page says that they are still signed in and why

### Requirement: A mail link that does not work says so

The link of a mail that leads to the start of the web app SHALL, when it has
expired or is not valid and whoever opens it has no session, end on the sign-in
page with that said. The start MUST NOT take a place to go from its address.

#### Scenario: Dead link that leads to the start

- **WHEN** the start of the web app is opened with the error the service adds to
  a link that has expired or is not valid, by somebody without a session
- **THEN** the sign-in page says that the link does not work any more
- **AND** with a session the start leads to the projects, and without an error it
  says nothing about a link
