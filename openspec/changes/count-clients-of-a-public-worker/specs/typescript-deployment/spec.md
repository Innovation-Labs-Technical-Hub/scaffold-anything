## ADDED Requirements

### Requirement: Address of a client on Workers

On Cloudflare Workers the service SHALL count sign-in attempts from outside by
the address that Cloudflare gives, and MUST NOT believe what a client says about
its own address. It SHALL believe the web app about the address of a client, on
a way that no request from outside can take.

#### Scenario: Address made up by a client of the Worker

- **WHEN** a client that reaches the service on Workers directly names another address with each sign-in attempt
- **THEN** its attempts count as those of one client, and further ones are refused

#### Scenario: Client of the web app on Workers

- **WHEN** clients sign in through the web app, on Workers too
- **THEN** the attempts of each one count apart, by the address the web app gives
