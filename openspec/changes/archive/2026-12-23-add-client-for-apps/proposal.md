## Why

A mobile and a desktop app need the same API as the web app. Today each app
would write its own calls, and the API refuses every request that does not come
from a page of the web app.

## What Changes

- The contract of a service has the calls next to the shapes: one typed client
  for every TypeScript app. An app only says how a request is sent.
- The web app uses that client.
- The service can be told which apps outside the browser may use it. Without
  that setting nothing changes: only the web app may.
- Links in mails keep leading to the web app, never into an app.

## Capabilities

### Modified Capabilities

- `typescript-service`: the client in the contract, and requests from apps.

## Impact

Contract, origin check and settings of the service module; the request helper
of the web app; a decision record on sign-in outside the browser.
