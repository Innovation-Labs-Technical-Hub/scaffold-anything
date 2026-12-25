## ADDED Requirements

### Requirement: A blocked install script is explained

The README of a project whose `bun install` blocks a postinstall SHALL say that
this is expected and name the package.

#### Scenario: Project with a web app

- **WHEN** a project with a web app is generated
- **THEN** its README says that `bun install` blocks the postinstall of `@astryxdesign/core`

#### Scenario: Project without a web app

- **WHEN** a project without a web app is generated
- **THEN** its README says nothing about a blocked postinstall

#### Scenario: Project with a mobile app

- **WHEN** a project with a mobile app is generated
- **THEN** its README also names `@parcel/watcher`
