# Phase 04: Default mobile and desktop

Depends on: phase 02. Status: pending.

## Context

Defaults: Expo with Expo Router and NativeWind for mobile, Maestro for
device tests; Wails 3 with the default web stack for desktop. The desktop
default adds Go, a second ecosystem: the layout question in
`.design/decisions/0011-generated-layout.md` must be decided before this
phase.

## Requirements

- Modules: Expo app, NativeWind, Maestro flows; Wails 3 shell reusing the
  web module's UI.
- The API client for both is generated from `contracts/openapi/`.
- Android build and Maestro run in tier 5 on Linux; iOS build in tier 5 on
  macOS runners; desktop builds on Linux, Windows and macOS.

## Acceptance criteria (a person can check)

- A generated project with web, mobile and desktop runs the mobile app in
  Expo Go against the local API, and the desktop app opens the same screens.
- The Maestro sign-in flow passes on an Android emulator in CI.
- The iOS app builds on a macOS runner (CI log).
- The desktop binary is produced for three platforms (CI artifacts).

## Risk and rollback

Risk: iOS cannot be checked on Linux machines; the option stays hidden until
tier 5 has run on macOS. Rollback: withdraw the modules from the catalog.
