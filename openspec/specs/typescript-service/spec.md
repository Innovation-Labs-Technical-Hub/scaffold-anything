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
