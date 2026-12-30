# Phase 04: Default mobile and desktop

Depends on: phase 02. Status: built, and offered since 2026-12-30, after
`.github/workflows/platforms.yml` had passed. Decisions 0027, 0028 and 0029 are
accepted. The workflow runs every night on `main`. The iOS app was built and not
opened, and no real phone was used.

## Context

Defaults: Expo with Expo Router and NativeWind for mobile, Maestro for
device tests; Wails 3 with the default web stack for desktop. The desktop
default adds Go, a second ecosystem; its libraries go to `libs/core/go/`
(`.design/decisions/0024-ecosystem-level-in-libs.md`).

## Requirements

- Modules: Expo app, NativeWind, Maestro flows; Wails 3 shell reusing the
  web module's UI.
- The API client of the contract package serves web, mobile and desktop.
  `contracts/openapi/` is for clients in other languages.
- Android build and Maestro run in tier 5 on Linux; iOS build in tier 5 on
  macOS runners; desktop builds on Linux, Windows and macOS.

## Acceptance criteria (a person can check)

- A generated project with web, mobile and desktop runs the mobile app in
  Expo Go against the local API, and the desktop app opens the same screens.
- The Maestro sign-in flow passes on an Android emulator in CI.
- The iOS app builds on a macOS runner (CI log).
- The desktop binary is produced for three platforms (CI artifacts).

## Risk and rollback

Risk: iOS cannot be checked on Linux machines, and GitHub often has no macOS
runner to give. Rollback: hold the option back again in
`catalog/options.toml`, or withdraw the modules from the catalog.
