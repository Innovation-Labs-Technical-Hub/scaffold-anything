## Why

The browser tests of a generated project start the API and the web app when
they do not run. After the tests both kept running: Playwright kills the one
process group it started, and Turborepo gives each server a group of its own.
What stays keeps the ports, and answers the next run with old code.

## What Changes

- The browser tests ask their servers to end, instead of killing the process
  that would end them.

## Capabilities

### Modified Capabilities

- `typescript-web`: what the browser tests leave behind.

## Impact

The Playwright configuration of the web app, and one more test in
`cargo xtask browser`.
