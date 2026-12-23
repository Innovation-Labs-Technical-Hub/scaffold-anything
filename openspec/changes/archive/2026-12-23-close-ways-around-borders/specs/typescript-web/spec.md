## ADDED Requirements

### Requirement: Nothing is lost while a page loads

A control that needs the scripts of the page SHALL be shown as not usable
until they have started.

#### Scenario: Button pressed too early

- **WHEN** a page with buttons is shown and its scripts have not started
- **THEN** the buttons are disabled, and work as soon as they are not
