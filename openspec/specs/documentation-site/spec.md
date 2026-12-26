# Documentation site Specification

## Purpose

What the documentation site says, what its check refuses and when it is
published. Design: `.design/decisions/0031-documentation-site.md`.

## Requirements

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
- **THEN** the home page, the page of the questions, the page of the combinations and the page of the limits say it is not offered, with that reason, and so does the page of the questions under a question that is asked only for it

### Requirement: Guides and contribution pages follow their sources

The guides SHALL give every offered combination as an answers file and a
command, and the page of the repository tasks SHALL show what the tasks say
about themselves.

#### Scenario: Combinations as answers files

- **WHEN** the offered combinations of the catalog are read
- **THEN** the page about answers files gives each of them as a file and a command, and none that is held back

#### Scenario: Tasks of the repository

- **WHEN** a task of the repository or a step of the release is added or changed
- **THEN** the page of the repository tasks shows it without an edit of the site

### Requirement: Quoted messages are the command's

Each message the site quotes MUST be the text the command prints, and every
message that reports a problem SHALL have an entry.

#### Scenario: Messages of the command

- **WHEN** a quoted message changes, or the command gets a problem message that no entry quotes
- **THEN** the step fails and names the message

#### Scenario: Message quoted in a text

- **WHEN** a sentence or a table shows a whole message as code without a mark, or a marked one no longer says what it says
- **THEN** the step fails and names the message

### Requirement: Links into the repository lead somewhere

The step SHALL follow each link a page has to a file of this repository, and
MUST refuse one that leads nowhere.

#### Scenario: Links into the repository

- **WHEN** a page links to a file or a heading of this repository that is not there
- **THEN** the step fails and names the page and the link

### Requirement: A reader can use every page

A task of the repository, run by CI and not part of the checks, SHALL read the
built site in a real browser, served below `/scaffold-anything/`, and MUST name
each fault it finds.

#### Scenario: Requests of every page

- **WHEN** every page is opened and the search is used
- **THEN** no request fails and none leaves the base path

#### Scenario: Narrow screen

- **WHEN** every page is opened 360 pixels wide, in light and in dark mode
- **THEN** the page does not scroll sideways, no text is cut off and the menu opens

#### Scenario: Search

- **WHEN** a reader searches `answers`, `tenancy` or `exit code`
- **THEN** the page about answers files, about tenants or about the commands is among the first five results

#### Scenario: Keyboard only

- **WHEN** a reader uses only the keyboard, from the home page to the questions through the menu or through the search
- **THEN** the page is reached, the focus is always visible and nothing traps it

#### Scenario: A fault a reader would meet

- **WHEN** a page has a fault these scenarios name, or there is no page to read
- **THEN** the task fails and names the fault

### Requirement: A proven commit of main is published

The site SHALL be published from a workflow of its own, only after `ci` ended
with success for a push to `main` of this repository, and MUST be built from
that commit with `cargo xtask docs`.

#### Scenario: Push to main that passed

- **WHEN** `ci` ends with success for a push to `main`
- **THEN** the site is built from that commit and published

#### Scenario: Run that publishes nothing

- **WHEN** `ci` ran for a pull request, also of a fork whose branch is named `main`, at night, for another branch or a tag, or did not end with success
- **THEN** nothing is built and nothing is published

#### Scenario: A publication run again

- **WHEN** a publication is run again, all of it or only the job that publishes
- **THEN** that job finds one site under the name it asks for, the one that was built last

### Requirement: Only the publication may write

Only the job that publishes SHALL have the rights to write the site, and also
the right to read the runs of `ci`. It MUST run nothing of the repository, and
the workflow MUST NOT take an artifact or a cache of another run.

#### Scenario: Rights of the publication

- **WHEN** the workflow runs
- **THEN** every other job may only read the repository, the job that publishes may write the site and read the runs of `ci` and no more, it checks out and compiles nothing, and every action is pinned by its commit

#### Scenario: Pages is not switched on

- **WHEN** the repository has no Pages site
- **THEN** only the job that publishes can fail

### Requirement: Older content never replaces newer

A publication SHALL do nothing when `ci` has passed on a commit pushed to `main`
later, in any attempt of that run, and publications MUST run one after another
without cancelling each other.

#### Scenario: An older commit arrives late

- **WHEN** a run of an older commit ends, or is run again, after `ci` passed on a newer one
- **THEN** nothing is published

#### Scenario: A newer commit did not pass

- **WHEN** `ci` has not passed on any newer commit, as it failed, was cancelled or has not finished
- **THEN** the older commit is published

#### Scenario: Newer commits cannot be told

- **WHEN** GitHub cannot be asked, or its answer does not name the run that started the publication
- **THEN** the publication fails and the site stays as it was

#### Scenario: Publications close together

- **WHEN** a publication is due while another one runs or waits
- **THEN** each waits for its turn and asks again whether a newer commit passed

### Requirement: Publishing does not touch releases

The release gate SHALL judge a commit without the publication.

#### Scenario: A publication that did not succeed

- **WHEN** a publication failed, was skipped or was cancelled
- **THEN** the release gate reads nothing of it, and the release workflow does not wait for it
