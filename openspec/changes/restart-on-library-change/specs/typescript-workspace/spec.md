## ADDED Requirements

### Requirement: Services follow changes in development

While `bun run dev` runs, a service SHALL restart when a file it has loaded
changes, its own or one of a library in `libs/`. This MUST hold on Linux, macOS
and Windows.

#### Scenario: Library changed in development

- **WHEN** a file that a service has loaded from a library in `libs/` changes while `bun run dev` runs
- **THEN** the service restarts and runs the changed file
