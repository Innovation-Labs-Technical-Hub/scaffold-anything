# Phase 07: Other web frameworks, Flutter, KMP and native mobile

Depends on: phase 04. Status: pending.

## Context

Rows W2, W3, M3-M6, D2 in the stack catalog.

## Requirements

- Next.js and React Router; then Nuxt and Angular; SvelteKit and Astro as
  alternatives.
- Flutter (Bloc, dio, go_router, Drift), Kotlin Multiplatform (Compose
  Multiplatform, Ktor, Koin, SQLDelight), native iOS (SwiftUI) and Android
  (Compose, Hilt, Room) in `apps/mobile/ios` and `apps/mobile/android`.
- Tauri (and Electron) for desktop.
- Boundary checks for Kotlin, Swift and Dart confirmed (proposals in
  `.design/boundary-enforcement.md`).

## Acceptance criteria (a person can check)

- Each new option generates, builds and passes its tests in CI with the
  default back end.
- Native iOS and Android both call the API through clients generated from the
  same OpenAPI file.

## Risk and rollback

Risk: the native iOS reference is stale; use it for structure only.
Rollback per option.
