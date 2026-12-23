## ADDED Requirements

### Requirement: Browser tests clean up

The browser tests of the project SHALL start the API and the web app when they
do not run, and SHALL end what they started. They MUST NOT end what ran before.

#### Scenario: End of the browser tests

- **WHEN** the browser tests end by success, by failure or by Ctrl-C
- **THEN** the servers they started have ended, and servers that ran before still run
