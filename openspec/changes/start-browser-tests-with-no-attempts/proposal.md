## Why

The service of a generated project takes only a few sign-ins, sign-ups and
mails for a new password from one address in a short time, and counts them in its
database. The browser tests all come from one address. Whether a test passes at
once, after waiting, or not at all so depends on the tests before it, on those
beside it and on a run shortly before.

## What Changes

- Before each browser test, the counted attempts are deleted from the
  PostgreSQL of the project's containers.
- Nothing is deleted through a Docker engine that is not on this machine.
- The browser tests run one at a time, and send each form once.
- The service, its limit and what it believes of a client stay as they are.

## Capabilities

### Modified Capabilities

- `typescript-web`: browser tests that do not depend on counted attempts.

## Impact

`e2e/` and `playwright.config.ts` of a generated web app, its README and the
guide of the documentation site. The browser tests need the containers of the
project, as its README already says. Docker has to run on this machine and be
reached over a local socket, and the service has to use the database of those
containers: a project whose database runs elsewhere cannot run them any more.
