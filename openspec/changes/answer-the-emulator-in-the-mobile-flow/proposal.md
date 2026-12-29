## Why

The flow on the emulator of Android failed before its first screen: the app
showed "Unable to load script". The server that gives the app its code, started
with `--localhost`, answers only a request that calls it by a name of this
computer. The emulator calls this computer `10.0.2.2` and was answered with 403.
The workflow of a generated project has the same step and the same fault.

## What Changes

- In both workflows, the step that runs the flow sets
  `EXPO_PACKAGER_PROXY_URL=http://10.0.2.2:8081`, so the emulator is answered.
- The step starts the flow only once the server answers the emulator's address,
  and otherwise fails with a message that says why.
- The README of the mobile app says what to set when `bun run start` serves an
  emulator of Android.

## Capabilities

### Modified Capabilities

- `typescript-mobile`: what the run of the flow on an emulator needs from the
  server that gives the app its code.

## Impact

`.github/workflows/platforms.yml`, and the mobile workflow and README of a
generated project. The `start` script of the app is unchanged.
