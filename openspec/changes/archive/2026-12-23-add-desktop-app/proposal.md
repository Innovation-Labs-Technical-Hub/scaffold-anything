## Why

Some products are used all day long, and their users want them in a window of
their own, still signed in after a restart. The questions have no answer for that
yet.

## What Changes

- A new platform, desktop: an app for Linux, macOS and Windows with Wails 3 in
  `apps/desktop/`. It shows the screens of the web app and signs in to the same
  service.
- The shell in Go opens the window, keeps the session in the store of the system
  and passes requests on. It has its own lint, tests and borders in the check of
  the project.
- The catalog reads the versions of Go modules, and checks their sums.
- The option is held back until its program was built and opened on every system.
  Nobody is offered it before that.

## Capabilities

### New Capabilities

- `wails-desktop`: what the generated desktop app shows, where it keeps the
  session, and what its parts may use.

### Modified Capabilities

- `catalog`: versions of Go modules are compared with the pins, and a Go module
  has its sums.

## Impact

Two new modules, `ecosystem.go` and `stack.desktop.go.wails`, new pins, and tested
combinations with a lock file of their own. Checking a combination with the
desktop app needs Go and golangci-lint. The web app reads the chosen colors once
more when its page runs, because the page of the desktop app is made ahead.
