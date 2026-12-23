## ADDED Requirements

### Requirement: Answers tell nothing about accounts

The service SHALL answer a sign-up in the same way whether or not the address
has an account.

#### Scenario: Sign-up that is not valid

- **WHEN** a sign-up has a name or another text the service cannot store
- **THEN** the answer is the same refusal for an address with an account and for one without
