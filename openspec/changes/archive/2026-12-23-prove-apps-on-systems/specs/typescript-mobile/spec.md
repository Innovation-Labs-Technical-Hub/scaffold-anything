## ADDED Requirements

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
