## MODIFIED Requirements

### Requirement: Same project on every system

The released command SHALL create the same bytes from the same answers on every
system it is released for, and a release MUST be refused when one differs for a
combination that is compared.

#### Scenario: Sources with other line ends

- **WHEN** the repository is checked out on a system that uses other line ends
- **THEN** the sources built into the command have the same bytes as everywhere else

#### Scenario: One system writes something else

- **WHEN** the command of one system records other bytes for a project than the others
- **THEN** no release is assembled, and the system and the file are named

## ADDED Requirements

### Requirement: Every offered combination is compared

The comparison between the systems SHALL cover every tested combination that the
released command offers, each with one fixed name, short name, copyright holder
and year. A tested combination with an option that is held back is not compared,
because the released command refuses to create it. Answers that are offered but
are no tested combination are not compared.

#### Scenario: Every offered combination is created

- **WHEN** the command of a system is packed
- **THEN** it creates each tested combination it offers, and the record names each with its files

#### Scenario: Difference in one combination only

- **WHEN** one system records other bytes for one combination only
- **THEN** no release is assembled, and the system, the combination and the file are named
