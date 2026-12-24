## ADDED Requirements

### Requirement: Names the system cannot store

The tool SHALL refuse, before it writes anything, to create a directory with a
name that Linux, macOS or Windows cannot store, and SHALL say which name and
why. On Windows it MUST check the names as they were typed, before the system
reads them as other paths: a name that ends with a dot or a space is refused
even when Windows would open another directory with it, and so is a path that
starts with a drive letter and `:` followed by a name, with or without `.\` or
`./` between.

#### Scenario: Name the system cannot store

- **WHEN** the user names `con`, `a:b`, `nul/demo` or a name that ends with a dot as the new directory
- **THEN** the tool exits non-zero, names it with the reason, and writes nothing
