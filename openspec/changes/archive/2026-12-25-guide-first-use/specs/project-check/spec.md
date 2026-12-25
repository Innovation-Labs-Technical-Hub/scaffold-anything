## MODIFIED Requirements

### Requirement: One kind of separator

`scaffold doctor` SHALL write each path with one kind of separator, and what
lies in the project from the project directory, with `/` on every platform.
Another path SHALL use `/` when relative, and on Windows `\` when it starts with
a drive, a share or a separator. An argument that the command line parser
refuses is quoted as typed, and text quoted from a damaged record keeps its
separators.

#### Scenario: Paths written one way

- **WHEN** it reports a file inside the project on Windows
- **THEN** the path holds only `/`

#### Scenario: Directory typed with both separators

- **WHEN** it is run on Windows for a directory typed as `sub/.\demo`
- **THEN** it writes the directory as `sub/demo`, also in a command it says to run

#### Scenario: Directory given in full

- **WHEN** it is run on Windows for a full path, with or without the `\\?\` prefix
- **THEN** the directory it writes holds only `\` and does not start with `\\?\`

#### Scenario: Refused name

- **WHEN** it is run on Windows for a name that Windows would read otherwise, typed as `C:./demo`
- **THEN** it writes the name as `C:.\demo`

#### Scenario: Refused argument

- **WHEN** the command line parser refuses an argument, such as a second directory `extra/a\b`
- **THEN** the argument is quoted as typed

#### Scenario: Damaged record

- **WHEN** what was recorded in the project cannot be used
- **THEN** it names the file as `.scaffold/files.toml` or `.scaffold/answers.toml`

#### Scenario: Path quoted from a damaged record

- **WHEN** the record holds a path with both separators that it cannot use
- **THEN** the quote of that path keeps both

#### Scenario: Error that names a file of the project

- **WHEN** a file or directory of the project stops the check
- **THEN** the error names it from the project directory, with `/`

#### Scenario: Command for a directory with a space

- **WHEN** it says to run a command for a directory whose path holds a space
- **THEN** the command holds the path in double quotes
