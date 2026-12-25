## ADDED Requirements

### Requirement: Paths written without the Windows prefix

On Windows, a path the command writes MUST NOT start with `\\?\`: a path on a
drive SHALL start with the drive, a path on a share with `\\` and the server,
and any other such path with `\\.\`. An argument that the command line parser
refuses is quoted as typed, and text quoted from a damaged record or from a file
is left as it is.

#### Scenario: Paths of a new project

- **WHEN** `scaffold new` creates, shows or updates a project on Windows
- **THEN** the review, the plan and the closing message write its directory without the prefix

#### Scenario: Refusal that names a path

- **WHEN** `scaffold new` refuses on Windows and names a path
- **THEN** the path is written without the prefix, also when it was typed with it

#### Scenario: Directory on a share

- **WHEN** a path of the system is on a share
- **THEN** it is written as `\\server\share\...`

#### Scenario: Long path

- **WHEN** a path is longer than 260 characters
- **THEN** it is written in full and without the prefix
