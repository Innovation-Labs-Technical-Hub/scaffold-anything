## ADDED Requirements

### Requirement: No page about something that is not released

A commit MUST be refused while a page of the documentation site in it, or a text
that a page is generated from, says that something is "not released yet".

#### Scenario: Page about something that is not released

- **WHEN** a page in `docs/pages/` of the commit has the note, in any case and also over two lines
- **THEN** the release is refused and names each page that has it

#### Scenario: Note with markup inside its words

- **WHEN** a part of the note is bold, in a link or in a tag, or the note goes on in the next line of a quotation
- **THEN** the release is refused as for the plain note

#### Scenario: Note in a text that a page is generated from

- **WHEN** a text of the catalog or of the command has the note, and no page in `docs/pages/` does
- **THEN** the release is refused and names the file of that text
