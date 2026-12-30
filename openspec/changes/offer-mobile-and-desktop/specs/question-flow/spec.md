## ADDED Requirements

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
