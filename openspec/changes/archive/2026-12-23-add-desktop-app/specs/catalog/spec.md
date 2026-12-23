## MODIFIED Requirements

### Requirement: Lock files in step

A module that owns a whole dependency workspace SHALL carry its lock file.
For a workspace that several modules add members to, the catalog SHALL store
one lock file for each tested combination. A Go module SHALL carry its sums. The
check MUST fail when a lock file does not agree with the manifests it belongs to.

#### Scenario: Lock file out of step

- **WHEN** a module's dependency manifest and its lock file name different versions
- **THEN** the catalog check fails and names the module and the dependency

#### Scenario: Tested combination without its lock file

- **WHEN** no stored lock file agrees with the manifests of a tested combination
- **THEN** the catalog check fails and names the combination and what differs

#### Scenario: Go module without a sum

- **WHEN** a Go module needs another one at a version that its sums do not have
- **THEN** the catalog check fails and names the module and the dependency
