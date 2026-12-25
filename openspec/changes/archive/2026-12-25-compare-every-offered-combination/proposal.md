## Why

The release compared the project that each system makes from one answers file.
A difference that shows only with other answers did not stop a release.

## What Changes

- Each built command creates every tested combination that it offers, and the
  records of all of them are compared.
- A combination with an option that is held back is left out, as the command
  refuses to create it. It is compared as soon as the option is offered.

## Capabilities

### Modified Capabilities

- `release`: what is compared between the systems.

## Impact

`cargo xtask release package`. Six runs of the built command for each system
where there was one, of nine tested combinations.
