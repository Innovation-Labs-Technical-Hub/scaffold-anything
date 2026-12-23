# typescript-deployment Specification

## Purpose

How the generated apps and services run in production, and what their CI
checks before.

## Requirements

### Requirement: One code for two places

The service and the web app SHALL run from the same code in a container and on
Cloudflare Workers, and the check of the project MUST fail when one of them
cannot be made into a Worker.

#### Scenario: Code that Workers cannot run

- **WHEN** code a Worker needs imports something that only Bun has
- **THEN** the check of the project fails without an account and names the import

#### Scenario: Mail after the answer

- **WHEN** a request on Workers ends while its mail is still being sent
- **THEN** the Worker lives until the mail is sent, and then closes its database connections

### Requirement: Whole app in containers

The Compose profile `app` SHALL build the images, bring the database up to
date and start the service and the web app. Only the web app SHALL be
reachable from the machine.

#### Scenario: Built images

- **WHEN** a new project is set up and the profile is started
- **THEN** a user can sign in at the address of the web app, and the service has no address on the machine

### Requirement: No CI without a lock file

The workflows of the project MUST install exactly what the lock file names.

#### Scenario: Lock file not committed

- **WHEN** the lock file is missing
- **THEN** the installation stops before it chooses any version, and says which command writes the file and that it is to be committed
