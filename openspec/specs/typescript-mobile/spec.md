# typescript-mobile Specification

## Purpose

What the generated mobile app does for its users, where it keeps their session,
and what its parts may reach.

## Requirements

### Requirement: Accounts in the mobile app

The mobile app SHALL let somebody create an account, sign in, ask for a new
password and sign out, with the accounts of the web app. Without a session it
MUST show only the screens for that.

#### Scenario: Screen without a session

- **WHEN** nobody is signed in and the app is opened at the address of a project
- **THEN** the sign-in is shown, nothing about the project is asked for, and the projects follow after the sign-in

#### Scenario: Signing out

- **WHEN** the user signs out
- **THEN** the sign-in is shown and nothing of the user is left on the screens or in the secure store, also when the service cannot be reached

### Requirement: Session in the secure store

The app SHALL keep the session in the secure store of the system only, readable
only while the phone is unlocked and never part of a backup. An app that is built
for others MUST send it over https only.

#### Scenario: Session on the phone

- **WHEN** a user has signed in
- **THEN** the secure store holds the session with that protection, and each request to the service carries it

#### Scenario: App for others without https

- **WHEN** an app is built for others with an address that is not https, or with none
- **THEN** it does not start, and says which setting is wrong

#### Scenario: Session kept somewhere else

- **WHEN** a screen, a component or a use case imports the secure store, the sign-in library or another storage
- **THEN** the boundary check fails and names the rule

### Requirement: The app names itself

Every request of the app SHALL name the app by its scheme, in a build and in Expo
Go alike. Links in the mails that it asks for MUST lead to the web app.

#### Scenario: Request of the app

- **WHEN** the app sends a request to the service
- **THEN** the request names the scheme of this app and no website

#### Scenario: Link in a mail

- **WHEN** the app asks for a mail with a link
- **THEN** the link leads to a page of the web app, whatever address the phone reaches the web app under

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

### Requirement: Web and mobile in one workspace

A project with a web and a mobile app SHALL give each the version of React that
it is made for. Its own check MUST include the types, the tests and the code of
the mobile app for Android and for iOS.

#### Scenario: Fresh project with a mobile app

- **WHEN** a project with a mobile app has just been created and installed
- **THEN** its own check passes, and makes the code for Android and for iOS with React in one version

### Requirement: Mobile app proven on a device

The project SHALL have a flow that uses the app on a device as a person does, from
the sign-up to the sign-out, and MUST run it on an emulator of Android when the
app changed on the main branch. It MUST build the app for iOS then as well.

#### Scenario: Flow for another app

- **WHEN** the app gets an identifier of its own and the flow still opens the old one
- **THEN** the tests of the app fail and name both

#### Scenario: Fields the flow types into

- **WHEN** a field that the flow types into gets another name, or its form shows no name
- **THEN** the tests of the app fail

### Requirement: Password only while it is sent

The mobile app SHALL keep a password no longer than the attempt it is for.

#### Scenario: Password after signing in

- **WHEN** a user has signed in or signed up
- **THEN** no part of the app that outlives the form still has the password

### Requirement: The flow starts against a server that answers the emulator

A workflow that runs the flow on an emulator of Android SHALL start it only once
the server that gives the app its code answers the emulator's address, and
otherwise MUST fail within a time limit and say whether the server refused that
address, ended, or did not answer. A check of the server that the emulator needs
off MUST be off by a setting that only the step that runs the flow has. The
server that step starts may keep running, with the check off, in later steps.

#### Scenario: Server that answers the emulator

- **WHEN** the server answers the emulator's address, at once or after a while
- **THEN** the flow runs

#### Scenario: Server that refuses the emulator

- **WHEN** the server answers the emulator's address with 403
- **THEN** the step fails, says that the server refuses the emulator, and runs no flow

#### Scenario: Server that ends before it answers

- **WHEN** the server ends before it has answered
- **THEN** the step fails, says that the server ended, and runs no flow

#### Scenario: Server that never answers

- **WHEN** the server does not answer within the time limit
- **THEN** the step fails, says that there was no answer, and runs no flow

#### Scenario: Server checked everywhere else

- **WHEN** the workflows and the scripts of the app are read
- **THEN** no other step of a workflow sets `EXPO_PACKAGER_PROXY_URL` or
  `REACT_NATIVE_PACKAGER_HOSTNAME`, no workflow runs `start:lan` or passes
  `--lan`, and the `start` script of the app starts the server with
  `--localhost`

### Requirement: The web app is where the emulator reaches it

A workflow that runs the flow on an emulator of Android SHALL start the web app
so that it listens on `127.0.0.1`, this computer only, which is where the
emulator arrives.

#### Scenario: Web app the emulator reaches

- **WHEN** the workflow starts the web app on a computer where `localhost` is
  also `::1`
- **THEN** it listens on `127.0.0.1`, and no other step sets `NODE_OPTIONS`

### Requirement: A sign-in stays in the app

A sign-in with an address and a password SHALL go on in the app. It MUST NOT
open a browser.

#### Scenario: Sign-in stays in the app

- **WHEN** a person signs in with their address and password
- **THEN** no browser is opened and the app goes on

### Requirement: The app says when the service does not answer

Where the mobile app shows why a request failed, and the request got no answer,
it SHALL say that the service does not answer.

#### Scenario: Phone that does not reach the service

- **WHEN** a request fails before any answer comes, on a phone, whose `Response`
  has no `json` of its own
- **THEN** where the app shows why, it says that the service does not answer
