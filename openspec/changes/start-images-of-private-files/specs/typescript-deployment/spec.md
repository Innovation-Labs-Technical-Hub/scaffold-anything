## ADDED Requirements

### Requirement: Images from any permissions

Every image of a project SHALL work whatever the permissions of the files it is
built from, and its user MUST NOT own what is in it.

#### Scenario: Images of private files

- **WHEN** an image is built from a project that only its owner may read, as after `umask 077`
- **THEN** the user the image runs as can read every file of the app in it
