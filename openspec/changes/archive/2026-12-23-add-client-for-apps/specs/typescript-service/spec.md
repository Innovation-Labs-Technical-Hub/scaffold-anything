## ADDED Requirements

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
