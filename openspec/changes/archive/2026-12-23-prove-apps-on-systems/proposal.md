## Why

The mobile and the desktop app are checked without a phone and without a window.
Whether somebody can sign in on Android, whether the app builds for iOS, and
whether a program for macOS and Windows opens at all is not known. Both options
are held back until it is.

## What Changes

- The mobile app gets a flow for Maestro that uses it on a device as a person
  does: sign up, confirm the address, sign in, work, come back, sign out.
- The desktop app gets a command that opens the finished program and waits until
  its screens reach the service.
- A project gets a workflow for each of the two apps: the flow on an emulator of
  Android, the build for iOS, and the program made and opened on Linux, macOS and
  Windows.
- This repository runs the same steps on a generated project every night. An
  option is offered when they have passed.
- Android follows the colors of the system, which needs a package of Expo.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `typescript-mobile`: how the app is proven on a device.
- `wails-desktop`: how the program is proven on each system.
- `catalog`: the version of a tool that a workflow downloads is pinned, and what
  releases an option that is held back.

## Impact

Two new workflows in generated projects that run on `main` only, because machines
with macOS cost more. One new workflow here. New pins: Maestro, `expo-system-ui`,
and the action that keeps the programs.
