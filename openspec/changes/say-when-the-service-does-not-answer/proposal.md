## Why

When the mobile app of a generated project cannot reach its service on a
device, it says "That did not work" where it means "The service does not
answer". The app makes an answer of the failed request with `Response.json`,
which the `Response` of a phone does not have, so that throws a `TypeError`.
The tests run in Node.js, where it exists.

## What Changes

- The app makes that answer with `new Response`, which a phone has.
- The test of a phone without a network runs with the `Response` of React
  Native.
- The README of the mobile app names the sentence a person now sees.

## Capabilities

### Modified Capabilities

- `typescript-mobile`: the app says that the service does not answer.

## Impact

`src/platform/send.ts`, its test and the README of a generated mobile app.
