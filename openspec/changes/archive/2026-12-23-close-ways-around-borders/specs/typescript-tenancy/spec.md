## MODIFIED Requirements

### Requirement: Every user has a workspace

A user SHALL have a workspace of their own from the first sign-in on, also
when two sign-ins happen at once. A sign-in MUST NOT make the user a member of
a workspace that exists already.

#### Scenario: First sign-in

- **WHEN** a new user confirms their address
- **THEN** they can store data at once, in a workspace nobody else belongs to

#### Scenario: Founder who was removed

- **WHEN** the founder of a workspace is removed from it and signs in again
- **THEN** they start in a new workspace, and see and change nothing of the one they founded
