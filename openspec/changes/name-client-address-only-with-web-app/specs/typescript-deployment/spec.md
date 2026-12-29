## ADDED Requirements

### Requirement: Address of a client in containers

In the containers of a project with a web app, the service SHALL take the address
of a client from the web app. In a project without one, the Compose configuration
of a new project MUST NOT name a header for the service to take it from.

#### Scenario: Containers with a web app

- **WHEN** the effective Compose configuration of a new project with a web app is read
- **THEN** the service takes the address of a client from the header the web app sets

#### Scenario: Containers without a web app

- **WHEN** the effective Compose configuration of a new project without a web app is read
- **THEN** the service is given no header to take the address of a client from
