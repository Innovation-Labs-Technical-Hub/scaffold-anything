## ADDED Requirements

### Requirement: Options held back until they are proven

An option whose proof needs a system the checks of this repository do not run
on SHALL be held back with its reason. The checks MUST generate and test its
combinations like all others.

#### Scenario: Option held back

- **WHEN** an option is held back and is in a tested combination
- **THEN** the checks of the repository create and check that combination, and an option held back without a reason is refused

### Requirement: Another version for one module

A pinned version SHALL hold for every module, unless a second pin names the one
module it is for and why. That module MUST use its own pin and every other one
the general pin.

#### Scenario: Version for one module

- **WHEN** a package is pinned for all modules and once more for one of them
- **THEN** the catalog check accepts each version only where its pin holds, and refuses a second pin without a reason or for a module that does not exist

#### Scenario: Update of a version for one module

- **WHEN** the update command finds a newer version of a package that is pinned for one module
- **THEN** it leaves that pin as it is and names it with its reason
