## MODIFIED Requirements

### Requirement: Options held back until they are proven

An option whose proof needs a system the checks of this repository do not run
on, and that has not passed there, SHALL be held back with its reason. It MAY be
offered once that proof has passed. The checks MUST generate and test its
combinations like all others.

#### Scenario: Option held back

- **WHEN** an option is held back and is in a tested combination
- **THEN** the checks of the repository create and check that combination, and an option held back without a reason is refused

#### Scenario: What releases an option

- **WHEN** a module of an option that is proven on other systems changes a command of its workflow
- **THEN** the checks fail until the workflow that proves the option here runs the same command
