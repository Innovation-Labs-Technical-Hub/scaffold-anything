## ADDED Requirements

### Requirement: Browser tests do not depend on counted attempts

The browser tests of the project SHALL start each test with no attempts counted
by the service, and SHALL run one test at a time. To do so they delete the
counted attempts from the PostgreSQL of the project's containers. They MUST NOT
delete anything from another database. So they need a Docker on this machine
that is reached over a local socket, and a service that uses the database of
those containers.

#### Scenario: Attempts counted before

- **WHEN** a browser test starts after the address of the tests has used up its sign-ins
- **THEN** it can sign in as if nobody had tried before
- **AND** the service still refuses sign-ins that are too many

#### Scenario: Docker on another machine

- **WHEN** the browser tests run while Docker is set to an engine that is not on this machine
- **THEN** they delete nothing and say why
