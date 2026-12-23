# Question flow Specification

## Purpose

The questions the `scaffold new` command asks, their order, and how the
answers are limited to tested combinations. Design: `.design/question-flow.md`.

## Requirements

### Requirement: Questions follow one tree

The tool SHALL ask its questions in the order of one tree: project identity,
then whether a backend-as-a-service is used, then platforms, then per-platform
stack choices, then cross-cutting choices, then infrastructure, then a review.

#### Scenario: Order of the first questions

- **WHEN** a user runs `scaffold new` in a terminal
- **THEN** the tool asks for the project name, directory, license and copyright holder before any stack question

#### Scenario: BaaS answer skips back-end questions

- **WHEN** the user answers yes to the backend-as-a-service question
- **THEN** the tool asks the provider, sign-in, payments and observability questions of that branch and does not ask the back-end language or framework questions

### Requirement: Only tested options are offered

A question MUST offer only options that the catalog lists as tested together
with the answers already given.

#### Scenario: Untested option hidden

- **WHEN** the catalog has no tested combination of the chosen back end with an option
- **THEN** that option is not shown in the list

#### Scenario: Single remaining option

- **WHEN** filtering leaves exactly one option for a question
- **THEN** the question is skipped and the choice is shown in the review

### Requirement: Defaults on every question

Every question SHALL have a default, and `scaffold new --default` SHALL accept
every default without asking.

#### Scenario: Default run asks nothing

- **WHEN** a user runs `scaffold new --default` with a project name
- **THEN** no question is asked and the review shows the default for every answer

### Requirement: Review before writing

The tool SHALL show every answer and the resulting plan before writing
anything, and MUST write nothing if the user does not confirm.

#### Scenario: User cancels at review

- **WHEN** the user declines at the review step
- **THEN** no file or directory is created and the exit code is non-zero

### Requirement: Texts kept apart from logic

Every question, option label and message shown to the user SHALL come from a
message catalog keyed by id, in English first.

#### Scenario: Missing message id

- **WHEN** a module manifest names a message id that the catalog does not contain
- **THEN** validation of the module fails and names the id
