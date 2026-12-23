## MODIFIED Requirements

### Requirement: Only tested options are offered

A question MUST offer only options that the catalog lists as tested together
with the answers already given, and that are not held back. A question with no
option MUST NOT be shown.

#### Scenario: Untested option hidden

- **WHEN** the catalog has no tested combination of the chosen back end with an option
- **THEN** that option is not shown in the list

#### Scenario: Option held back hidden

- **WHEN** an option is held back
- **THEN** it is not shown in the list, and an answers file that names it is refused

#### Scenario: Single remaining option

- **WHEN** filtering leaves exactly one option for a question that takes one option
- **THEN** the question is skipped and the choice is shown in the review

#### Scenario: Nothing to offer yet

- **WHEN** no platform has a tested option
- **THEN** no platform question is shown and the tool says that it creates the baseline only
