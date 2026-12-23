# typescript-service Specification

## Purpose

What the generated TypeScript service does when it runs, and what it refuses.

## Requirements

### Requirement: Settings from the environment

The service SHALL read its settings once when it starts and MUST NOT start
without a secret for sessions or with a setting that is not valid. The
message MUST name the setting and never show its value.

#### Scenario: No secret

- **WHEN** the service starts without a secret, or with one that is too short
- **THEN** it ends with an error that names the setting

### Requirement: Rights of the service

The service SHALL connect with a role that owns no table, is no superuser and
cannot bypass row-level security, and MUST refuse to start with another one.

#### Scenario: Role of the owner

- **WHEN** the service is given the role that runs the migrations
- **THEN** it refuses to start and says which role to use

### Requirement: Users sign in

A person SHALL be able to create an account with e-mail and password, sign
in, sign out and reset a forgotten password. Every other request to the API
MUST carry a valid session.

#### Scenario: Request without a session

- **WHEN** a request without a session asks for data
- **THEN** it is answered with status 401 and no data

#### Scenario: Request from another website

- **WHEN** a request that changes something comes from an origin that is not the web app's
- **THEN** it is refused with status 403 and nothing changes

#### Scenario: Data of somebody else

- **WHEN** a user asks for a project of another user by its id
- **THEN** the answer is the same as for a project that does not exist

### Requirement: Errors say no more than they should

An error SHALL be answered as `application/problem+json`. A rule that says no
gives its code; a defect gives no detail. Neither the answer nor the log MUST
hold the values of a database statement.

#### Scenario: Statement that fails

- **WHEN** the database refuses a statement
- **THEN** the error that is logged has the code and names of the database and no value

### Requirement: Contract in step

The description of the API in `contracts/openapi/` and the migrations SHALL
agree with the code.

#### Scenario: Route changed without the description

- **WHEN** a schema of the contract changes and the description does not
- **THEN** the tests fail and say how to write it anew

#### Scenario: Table changed without a migration

- **WHEN** a table declaration changes and no migration follows
- **THEN** the tests fail and say how to make one

### Requirement: Closed door to the database

The database library SHALL take from a module only expressions it made
itself, as it made them, and only the tables the service lists. Anything else
MUST fail before a statement reaches the database.

#### Scenario: SQL of a module

- **WHEN** a module changes an expression, or brings an object that looks like one
- **THEN** the library refuses it, and the database gets no statement

#### Scenario: Table of somebody else

- **WHEN** a module declares a table that belongs to another module or to the accounts, and asks for its rows
- **THEN** the library refuses it

### Requirement: New password ends what the old one opened

A new password SHALL end every other session of the user and every link for
choosing a password that was sent before.

#### Scenario: Older link

- **WHEN** a user asked for two links and chose a password with one of them
- **THEN** the other one does not work any more

#### Scenario: Password changed while signed in

- **WHEN** a signed-in user changes the password
- **THEN** their other sessions end, whatever the request asked for

### Requirement: Answers tell nothing about accounts

The service SHALL answer a sign-up in the same way whether or not the address
has an account.

#### Scenario: Sign-up that is not valid

- **WHEN** a sign-up has a name or another text the service cannot store
- **THEN** the answer is the same refusal for an address with an account and for one without

### Requirement: One client in the contract

The contract of the service SHALL have a call for every route of its modules,
which checks the answer against the shape of the contract. How a request is
sent MUST come from the app that uses it.

#### Scenario: Call that no route answers

- **WHEN** a call of the contract has another method or path than the routes of the service, or a route has no call
- **THEN** the tests of the service fail and name it

### Requirement: Apps outside the browser

The service SHALL accept requests that change something from an app it is told
about by its origin, `<scheme>://`, and MUST treat such a request like one of
the web app in every other respect. Without that setting it SHALL accept the
web app only. A request that names a website MUST be judged by that website
alone.

#### Scenario: App that is listed

- **WHEN** an app whose origin is in the settings signs in and stores something
- **THEN** it is answered like the web app

#### Scenario: App that is not listed

- **WHEN** a request that changes something names an app that is not in the settings, or no origin at all
- **THEN** it is refused with status 403 and nothing changes

#### Scenario: Website that poses as an app

- **WHEN** a page of another website sends a request that also names a listed app
- **THEN** it is refused with status 403, and no answer allows that website to send the name or to read anything

#### Scenario: Website in the list of apps

- **WHEN** the setting for apps holds the address of a website
- **THEN** the service refuses to start and names the setting

#### Scenario: Link that leads into an app

- **WHEN** a listed app asks for a mail whose link leads into the app
- **THEN** it is refused, because the link would carry the session with it
