## Why

Somebody who had not written the generated project tried to break it. A
founder who had been removed from a workspace came back as its owner with the
next sign-in. Code inside a module could reach raw SQL, the tables of other
modules, the settings and the network, and every check stayed green. The
instructions for adding a module and removing the sample failed as written.

## What Changes

- A sign-in never makes a member of a workspace that exists already.
- The database library takes only expressions it made itself, unchanged, and
  only the tables the service lists.
- The lint reads every file of a module, and refuses more ways out of it. The
  boundary check sees imports that lead outside the parts of the project, and
  through the contract, the kernel or the files between features.
- A new password ends every session and every older link. The service checks
  the name of an account itself.
- Buttons wait until they work, as the forms do.
- The instructions of the project are in an order that works.

## Capabilities

### Modified Capabilities

- `typescript-workspace`: more ways around a border are refused.
- `typescript-tenancy`: what happens to a founder who was removed.
- `typescript-service`: what the database library takes, and what a new
  password ends.
- `typescript-web`: buttons before the page reacts.

## Impact

`ecosystem.ts`, `library.database`, both variants of tenancy, the service and
the web app. A module that computes a default for a column, or changes an
expression after it was made, is refused at run time.
