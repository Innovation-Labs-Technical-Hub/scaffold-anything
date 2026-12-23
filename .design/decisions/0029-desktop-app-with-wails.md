# 0029. The desktop app shows the web app, built a second time

- Status: Accepted (tech lead)
- Date: 2026-12-23

## Context

The desktop app is Wails 3 with the default web stack, and it shows the same
screens as the web app. There were two ways to share them: move the screens into
a package that both apps use, or build the web app a second time as pages that
need no server. The web app must not get worse for it.

A window of Wails loads its pages from an address of its own, such as
`wails://localhost`. Cookies are not kept there, and a request to the service is
one to another origin.

## Decision

- **The screens stay in `apps/web/`,** and the desktop app builds them again: its
  own configuration of Vite, its own start of the client, and the mode of
  TanStack Start that needs no server. A package for the screens would take the
  routes, the texts and the styles out of the web app and leave a shell there,
  for a reader who looks for a screen to search in two places.
- **The shell stands between the pages and the web app.** It hands out the pages,
  and passes `/api/` on to the address of the web app, with the name of the app
  in `Expo-Origin`, as [0027](0027-sign-in-outside-the-browser.md) says. Of the
  headers of a page only `Accept`, `Accept-Language` and `Content-Type` go on.
- **The session never reaches a page.** The shell takes the cookies out of an
  answer, adds them to a request, and keeps them in the store of the system:
  Keychain, Credential Manager or Secret Service. Without a store the session
  ends with the app, and is written nowhere else.
- **The pages have no bridge to Go.** Wails offers one, and nothing here needs it.
  What a page can do is what the web app can do in a browser. A policy in the
  header of each page allows only the scripts that the app was built with.
- **The shell answers only the pages of the app.** Wails 3.1.0 has no way to keep a
  window from going to another website, and that website could then use the
  session. The header `Origin` alone does not tell the two apart: WebKitGTK leaves
  it out for a change that the app sends, and for one that a website sends without
  asking. But a website that sends JSON is named. So a change has to be JSON, and a
  request with a name that is not that of the app is refused. The client of the
  contract sends every change as JSON, also an empty one. A read goes through
  without a name, because the website does not see its answer; so a session never
  begins with one. The screens do not start in a frame: WebKitGTK does not read
  `frame-ancestors` for the address of an app.
- **The shell has no business rules.** It has a window, a menu, the store and the
  way to the service. One file imports Wails, one package the store.
- **Lint and tests need no window.** Wails has a build without one, so the check of
  a project runs on a machine without GTK, and proves nothing about a window. The
  lint looks at the code for each system, and at every file: `golangci-lint` passes
  over a file of another system in silence.
- **The sandbox of the web view stays on.** Ubuntu since 23.10 refuses it to a
  program without a profile of AppArmor, and WebKitGTK then ends the program with a
  trace. The app looks for this before it opens a window, and names the reason. A
  command prints a profile for this program alone, as AppArmor has one for the
  browser Epiphany, and an administrator loads it. Switching the sandbox off by
  itself would have been silent, and a changed setting of the system counts for
  every program. `bun run start` makes its program at a fixed place for this,
  because `go run` takes another one each time.
- **The shell knows the types of its files.** Go asks the system for them, and on
  Windows every program can change the answer. A web view does not run a script
  that comes as something else.
- **No `go.work` and no `libs/core/go/` yet.** There is one Go module, and nothing
  to share. Both come with a second one.

## Consequences

- A change of a screen reaches the desktop app with its next build. The two apps
  cannot drift apart, and the desktop app cannot have a screen of its own without
  a flag in the web app. A product that needs one makes that choice then.
- The web app reads the chosen colors once more when it starts in a browser,
  because a page made ahead knows no reader. That is its only change.
- The desktop app needs the web app, so nobody can choose it alone.
- What the pages send was measured with WebKitGTK only. If the web view of macOS or
  Windows names a page of the app differently, the sign-in fails there, and the log says why.
- The documentation of Wails advises addresses with `#` for routers. The shell
  answers each address with the page, so the web app keeps its addresses.
- Icons, installers, signing and updates are named as missing in the README of the
  app. Each needs an account or a decision that a template cannot make.
- `golangci-lint` is GPL-3.0. It is a tool that a developer runs, and no part of it
  is in a project or in its program.

## See

[boundary-enforcement.md](../boundary-enforcement.md),
<https://v3.wails.io/>, <https://github.com/zalando/go-keyring>.
