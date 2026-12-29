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

### Requirement: Images from any permissions

Every image of a project SHALL work whatever the permissions of the files it is
built from, and its user MUST NOT own what is in it.

#### Scenario: Images of private files

- **WHEN** an image is built from a project that only its owner may read, as after `umask 077`
- **THEN** the user the image runs as can read every file of the app in it

### Requirement: Address of a client on Workers

On Cloudflare Workers the service SHALL count sign-in attempts from outside by
the address that Cloudflare gives, and MUST NOT believe what a client says about
its own address. It SHALL believe the web app about the address of a client, on
a way that no request from outside can take.

#### Scenario: Address made up by a client of the Worker

- **WHEN** a client that reaches the service on Workers directly names another address with each sign-in attempt
- **THEN** its attempts count as those of one client, and further ones are refused

#### Scenario: Client of the web app on Workers

- **WHEN** clients sign in through the web app, on Workers too
- **THEN** the attempts of each one count apart, by the address the web app gives

### Requirement: Address of a client in containers

In the containers of a project with a web app, the service SHALL take the address
of a client from the web app. In a project without one, the Compose configuration
of a new project MUST NOT name a header for the service to take it from.

#### Scenario: Containers with a web app

- **WHEN** the effective Compose configuration of a new project with a web app is read
- **THEN** the service takes the address of a client from the header the web app sets

#### Scenario: Containers without a web app

- **WHEN** the effective Compose configuration of a new project without a web app is read
- **THEN** the service is given no header to take the address of a client from
