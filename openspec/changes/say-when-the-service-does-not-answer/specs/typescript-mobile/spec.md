## ADDED Requirements

### Requirement: The app says when the service does not answer

Where the mobile app shows why a request failed, and the request got no answer,
it SHALL say that the service does not answer.

#### Scenario: Phone that does not reach the service

- **WHEN** a request fails before any answer comes, on a phone, whose `Response`
  has no `json` of its own
- **THEN** the app says that the service does not answer
