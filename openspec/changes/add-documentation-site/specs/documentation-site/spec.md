## ADDED Requirements

### Requirement: The check builds the site

The checks of the repository SHALL build the documentation site, and MUST fail
when the site was not built.

#### Scenario: Site built by the check

- **WHEN** the step that builds the site runs after the packages of the site are installed
- **THEN** every page of the site is built anew, and the step passes

#### Scenario: Nothing was built

- **WHEN** the packages of the site are not installed, the build fails, or a page or the search index is not among what was built
- **THEN** the step fails and says which

### Requirement: Links lead somewhere

The step SHALL refuse a built page with a link, an image, a style or a script
that would not be found when the site is served below `/scaffold-anything/`, and
MUST name the page and the link.

#### Scenario: Link to a missing page

- **WHEN** a page links to a page or a file of the site that does not exist
- **THEN** the step fails and names the page and the link

#### Scenario: Link to a missing heading

- **WHEN** a page links to a heading that the page it names does not have
- **THEN** the step fails and names the page and the link

#### Scenario: Link outside the base path

- **WHEN** a page links to an address of the site without `/scaffold-anything/`
- **THEN** the step fails and names the page and the link

### Requirement: Reference pages follow their sources

The pages about the commands, the questions and options, the tested
combinations, the settings of a generated project and the versions SHALL be
written from those sources when the site is built.

#### Scenario: Commands of the command

- **WHEN** a command, an argument, an option or its text changes
- **THEN** the page of the commands shows it without an edit of the site, as `scaffold` on every system

#### Scenario: Questions of the catalog

- **WHEN** a question, an option or its text changes
- **THEN** the page of the questions shows its key, values, default, what it needs and its reason without an edit of the site

#### Scenario: Combinations of the catalog

- **WHEN** a tested combination changes
- **THEN** the page of the combinations shows its name, answers, tools and whether it is offered without an edit of the site

#### Scenario: Settings of a generated project

- **WHEN** a table of settings in a module changes
- **THEN** the page of the settings shows it, with the names of a generated project

#### Scenario: Versions of the catalog

- **WHEN** a pinned version or its license changes
- **THEN** the page of the versions shows it without an edit of the site

### Requirement: First steps match the release

The pages about installing and creating a first project SHALL take the commands
to check, unpack and run a download, and the tools a project needs, from what
the release itself says.

#### Scenario: Commands of a download

- **WHEN** a documented command of a release changes
- **THEN** the page about installing shows the changed command, and says before it that the builds are not signed or notarised

### Requirement: The described version is named

The site SHALL name the version it describes and link to its release.

#### Scenario: Version on every page

- **WHEN** a page is opened
- **THEN** it names the version of the command and links to the release of that version

### Requirement: Only what is offered is presented as available

The site SHALL present an option that is held back only as not offered, with the
reason the catalog gives.

#### Scenario: Held-back option

- **WHEN** an option is held back
- **THEN** the home page, the page of the questions and the page of the combinations say it is not offered, with that reason, and so does the page of the questions under a question that is asked only for it
