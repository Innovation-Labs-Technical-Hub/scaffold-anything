## ADDED Requirements

### Requirement: Documents that read as one

Documents several modules contribute to SHALL read as if one author wrote
them: sections come in the order the first module gives, and tables with the
same columns that meet become one table.

#### Scenario: Tables that meet

- **WHEN** two modules contribute a table with the same columns to the same section
- **THEN** the document has one table with the rows of both

#### Scenario: Place for a section

- **WHEN** a module names a section without text for it
- **THEN** a later contribution appears there, and without one the section is left out
