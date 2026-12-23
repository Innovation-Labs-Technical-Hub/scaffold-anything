# AGENTS.md

Instructions for work in this app, next to those of the whole repository.

- Read `README.md` for the layout and the commands, and `.principles/desktop.md`
  and `.principles/go.md` at the root for the rules.
- Change a screen in `apps/web/`, not here. This app has no screens of its own.
- Wails 3 differs from Wails 2, and most of what is written about Wails is about
  version 2. Read the source of the version in `go.mod`, or
  <https://pkg.go.dev/github.com/wailsapp/wails/v3/pkg/application>.
- Only `main.go` imports Wails, and only `internal/keychain` the store of the
  system.
- The code compiles only after `bun run build`, which makes the screens it holds.
  `bun run test` does not do that by itself; `bun run check` at the root does.
- Lint and tests use the tag `server` and no cgo, with which Wails needs no window
  and nothing of the system. So they run on every machine, and prove nothing about a
  window: open the app for that.
