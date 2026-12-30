## ADDED Requirements

### Requirement: A mail link that does not work says so

The link of a mail that leads to the start of the web app SHALL, when it does not
work any more, end on the sign-in page with that said. The start MUST NOT take a
place to go from its address.

#### Scenario: Dead link that leads to the start

- **WHEN** the start of the web app is opened with the error the service adds to
  a link that has expired or is not valid, by somebody without a session
- **THEN** the sign-in page says that the link does not work any more
- **AND** somebody with a session, and an address without an error, lead where
  they led before
