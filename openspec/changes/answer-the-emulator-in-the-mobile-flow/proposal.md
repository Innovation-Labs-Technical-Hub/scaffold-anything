## Why

The flow on the emulator of Android failed, on three faults one after the other:

1. The app showed "Unable to load script". The server that gives the app its
   code, started with `--localhost`, answered 403 to the emulator, which calls
   this computer `10.0.2.2`.
2. The app could not reach its service. On the Linux runner the web app listened
   on `::1` only, and the emulator arrives on `127.0.0.1`.
3. A sign-in opened a browser over the app, on a device of a person as well.

The workflow of a generated project has the same steps and the same faults.

## What Changes

- In both workflows, the step that runs the flow sets
  `EXPO_PACKAGER_PROXY_URL=http://10.0.2.2:8081`, so the emulator is answered.
- That step starts the flow only once the server answers the emulator's address,
  and otherwise fails with a message that says why.
- In both workflows, the step that starts the web app sets
  `NODE_OPTIONS=--dns-result-order=ipv4first`, so it listens on `127.0.0.1`.
- The app names a page of the web app for the link in a mail on a sign-up, and no
  longer on a sign-in.
- The start of the web app passes on why a mail link no longer works, so the
  sign-in says it: the link a phone sign-in sends again leads there now.
- The README of the mobile app says what to set for an emulator of Android.

## Capabilities

### Modified Capabilities

- `typescript-mobile`: what the run of the flow on an emulator needs from the
  two servers, and that a sign-in stays in the app.
- `typescript-web`: a mail link that leads to the start and does not work says so.

## Impact

`.github/workflows/platforms.yml`, and the mobile workflow, the README and the
sign-in of a generated app, and the start page of its web app. The normal start
scripts are unchanged.
