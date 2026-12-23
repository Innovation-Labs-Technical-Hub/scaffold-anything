## ADDED Requirements

### Requirement: Sign-out that is true

The app SHALL tell a user who wants to sign out whether that worked.

#### Scenario: Sign-out that fails

- **WHEN** a user signs out and the service does not answer
- **THEN** the page says that they are still signed in and why

## MODIFIED Requirements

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
