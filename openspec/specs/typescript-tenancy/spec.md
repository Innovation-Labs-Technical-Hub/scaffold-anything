# typescript-tenancy Specification

## Purpose

How a generated TypeScript service keeps the data of its tenants apart.

## Requirements

### Requirement: Two walls between tenants

With tenants in a shared schema, the data access library SHALL limit every
statement of a module to the tenant of the request, and the database MUST
refuse the rows of other tenants to the role of the service by itself. Either
of the two MUST hold without the other.

#### Scenario: Filter missing in the library

- **WHEN** the library does not add the tenant to its conditions any more
- **THEN** the tests of the service fail for the library, and those of the database's own policies still pass

#### Scenario: Policy missing in the database

- **WHEN** a table of tenants gets no policy
- **THEN** the tests of the service fail for the database, and a migration of such a table is refused

### Requirement: Tenant from stored rows only

The tenant of a request SHALL be the workspace of its session, as long as the
user belongs to it, and MUST NOT come from anything else in the request.

#### Scenario: Session in a workspace left behind

- **WHEN** a user is removed from the workspace their session is in
- **THEN** their next request gets no data, although the session still exists

#### Scenario: Workspace of somebody else

- **WHEN** a user asks for a project of another workspace by its id
- **THEN** the answer is the same as for a project that does not exist

### Requirement: Every user has a workspace

A user SHALL have a workspace of their own from the first sign-in on, also
when two sign-ins happen at once. A sign-in MUST NOT make the user a member of
a workspace that exists already.

#### Scenario: First sign-in

- **WHEN** a new user confirms their address
- **THEN** they can store data at once, in a workspace nobody else belongs to

#### Scenario: Founder who was removed

- **WHEN** the founder of a workspace is removed from it and signs in again
- **THEN** they start in a new workspace, and see and change nothing of the one they founded
