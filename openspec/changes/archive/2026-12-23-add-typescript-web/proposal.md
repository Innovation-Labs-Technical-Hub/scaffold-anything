## Why

The generated service can only be used with a tool for HTTP requests. A
product starts with a page where somebody signs in and works.

## What Changes

- A web app with React, TanStack Start, Tailwind and Astryx: sign-up, e-mail
  confirmation, sign-in, password reset, and pages for the sample projects and
  tasks.
- The browser talks to the web app only, which passes requests for the API on.
- Component tests, tests in a real browser at desktop and phone size, and
  Storybook.
- `web` becomes an answer to the question about platforms. It needs a back end,
  and `--default` creates both.

## Capabilities

### New Capabilities

- `typescript-web`: what the generated web app does, and what it may reach.

### Modified Capabilities

- `composition`: documents several modules contribute to read as one.

## Impact

New module `stack.web.ts.react-start`; the service gets a route for one
project and a contract for accounts; rules for apps in the boundary check;
combinations with and without the web app.
