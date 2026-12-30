# Question flow Specification

## Purpose

The questions the `scaffold new` command asks, their order, and how the
answers are limited to tested combinations. Design: `.design/question-flow.md`.

## Requirements

### Requirement: Questions follow one tree

The tool SHALL ask its questions in the order of one tree: project identity,
then whether a backend-as-a-service is used, then platforms, then per-platform
stack choices, then cross-cutting choices, then infrastructure, then a review.
Questions about a service SHALL be asked once for each service named.

#### Scenario: Order of the first questions

- **WHEN** a user runs `scaffold new` in a terminal
- **THEN** the tool asks for the project name, directory, license and copyright holder before any stack question

#### Scenario: BaaS answer skips back-end questions

- **WHEN** the user answers yes to the backend-as-a-service question
- **THEN** the tool asks the provider, sign-in, payments and observability questions of that branch and does not ask the back-end language or framework questions

#### Scenario: Questions per service

- **WHEN** the user names two services
- **THEN** the tool asks the language question for each of them by name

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

#### Scenario: Back from the review

- **WHEN** the user goes back at the review step
- **THEN** the last question is shown again with the answer given before

### Requirement: Texts kept apart from logic

Every question, option label and message shown to the user SHALL come from a
message catalog keyed by id, in English first.

#### Scenario: Missing message id

- **WHEN** a module manifest names a message id that the catalog does not contain
- **THEN** validation of the module fails and names the id

### Requirement: Questions usable in any terminal

The questions SHALL be answerable with arrow keys and by typing, SHALL offer a
way back one step that keeps the earlier answers, and MUST be readable without
color and in a terminal 40 columns wide.

#### Scenario: Back one step

- **WHEN** the user presses Esc at a question
- **THEN** the previous question is shown with the answer given before

#### Scenario: Typing selects

- **WHEN** the user types the beginning of an option's label in a list
- **THEN** that option is highlighted

#### Scenario: Narrow terminal

- **WHEN** the terminal is 40 columns wide
- **THEN** no text is cut off and the highlighted option is visible

#### Scenario: Without color

- **WHEN** `NO_COLOR` is set
- **THEN** no color code is written and the highlighted and default options are marked with characters

### Requirement: Leaving at any time

Ctrl+C SHALL end the command at any question with a non-zero exit code, and
MUST leave no file behind and the terminal in its normal mode.

#### Scenario: Ctrl+C at a question

- **WHEN** the user presses Ctrl+C at any question
- **THEN** the command ends, nothing was created and typed text is visible again

### Requirement: No terminal

Without a terminal the tool MUST NOT wait for input.

#### Scenario: No terminal and no answers

- **WHEN** `scaffold new` runs without a terminal and without `--default` or `--answers`
- **THEN** it exits non-zero at once and names both options

### Requirement: Options that need another

An option that is of no use without another option of the same question SHALL
say so in the catalog, and an answer that holds it without the other MUST be
refused with both names.

#### Scenario: Needed option left out

- **WHEN** an answer chooses the web app without the back end it signs in at
- **THEN** the answer is refused and names both

### Requirement: Names that are fixed

A question for names whose other answers are not tested SHALL be answered with
its default without being shown.

#### Scenario: Another name than the tested one

- **WHEN** an answers file gives another name for the service
- **THEN** it is refused and names the one that is tested

### Requirement: Held-back answers are all named

When the answers for a new project hold options that are held back, and nothing
else refuses the command first, the refusal MUST name every one of them with its
key, say that it is not offered yet, and give the reason the catalog records.

#### Scenario: One held-back option

- **WHEN** an answers file for a new project chooses one option that is held back
- **THEN** the refusal names it, says that it is not offered yet and why, and no project is written

#### Scenario: Several held-back options

- **WHEN** an answers file for a new project chooses two options that are held back
- **THEN** the refusal names both

### Requirement: The mobile and the desktop app are offered

The tool SHALL offer the mobile and the desktop app with the other platforms,
alone or together, in its questions and in answers files. Each MUST need the back
end and the web app.

#### Scenario: Apps in the questions

- **WHEN** the question about the platforms is asked
- **THEN** it offers the mobile and the desktop app, and neither is marked before the user marks it, and the text of each says what was not tried with it

#### Scenario: Apps chosen alone and together

- **WHEN** a new project is asked for with the mobile app, the desktop app or both, with the back end and the web app
- **THEN** it is created and `scaffold doctor` finds it in order

#### Scenario: App without what it needs

- **WHEN** platforms are chosen that hold one without another it needs
- **THEN** the answer is refused and names both, and nothing is written
