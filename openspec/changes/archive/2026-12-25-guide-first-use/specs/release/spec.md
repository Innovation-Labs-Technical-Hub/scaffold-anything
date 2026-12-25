## ADDED Requirements

### Requirement: The release page says what a first use needs

The page of a release SHALL say what Microsoft says Windows does with an unsigned
program, with a link to each page it takes this from, and that nobody has tried
it, and MUST NOT tell the reader to turn a protection off. It SHALL name the
tools a project of each offered combination needs, with the versions the project
pins, and SHALL give for each offered combination the command, and the answers
file where it takes one. The README of the repository SHALL say the same.

#### Scenario: Stopped by Windows

- **WHEN** the notes of a release are written
- **THEN** they say what Microsoft says SmartScreen and Smart App Control do with an unsigned program, link those pages, allow running it only after a correct check, say that nobody has tried it, and tell nobody to turn a protection off

#### Scenario: Tools before a project

- **WHEN** the notes of a release are written
- **THEN** they name for each offered combination the tools its project names, in the versions it names, and Docker for one that has containers

#### Scenario: Answers files on the page

- **WHEN** the notes of a release are written
- **THEN** they give for each offered combination a command that creates it, with the answers file it reads

#### Scenario: README agrees with the page

- **WHEN** the catalog or what a project needs changes
- **THEN** a check fails until the README says what the page says
