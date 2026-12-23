## ADDED Requirements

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
