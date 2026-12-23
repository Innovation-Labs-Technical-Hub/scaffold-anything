## ADDED Requirements

### Requirement: Password only while it is sent

The mobile app SHALL keep a password no longer than the attempt it is for.

#### Scenario: Password after signing in

- **WHEN** a user has signed in or signed up
- **THEN** no part of the app that outlives the form still has the password

## MODIFIED Requirements

### Requirement: Layers of the mobile app

The checks of the project SHALL keep the layers of a feature apart: a domain
that knows nothing but the contract, use cases that know no adapter, and
adapters that only the composition of the app knows. A feature MUST reach the
service through the client it is given.

#### Scenario: Domain that knows the phone

- **WHEN** a file of a domain imports a library, a screen or an adapter
- **THEN** the boundary check fails and names the rule

#### Scenario: Adapter used past its port

- **WHEN** a use case or a screen imports an adapter
- **THEN** the boundary check fails and names the rule

#### Scenario: Request sent past the client

- **WHEN** a feature, a component, a screen or shared code sends a request itself, by whatever name the platform or a library gives to that
- **THEN** the lint fails and says what to use

#### Scenario: Module of the phone past its library

- **WHEN** a feature, a component, a screen or shared code asks for a module of the phone by its name, or for the settings of the phone
- **THEN** the lint fails and says where it belongs

#### Scenario: Picture in the app

- **WHEN** a component or a feature shows a picture from the assets of its app
- **THEN** the lint, the boundary check and the type check pass

#### Scenario: Mobile app that reaches into the service

- **WHEN** a file of the app imports the database library or a module of the service
- **THEN** the boundary check fails and names the rule
