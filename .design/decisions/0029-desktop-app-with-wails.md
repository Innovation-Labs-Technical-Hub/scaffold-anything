# 0029. The desktop app shows the web app, built a second time

- Status: Proposed, for the tech lead to confirm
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
- **The shell has no business rules.** It has a window, a menu, the store and the
  way to the service. One file imports Wails, one package the store.
- **Lint and tests need no window.** Wails has a build without one, so the check of
  a project runs on a machine without GTK, and proves nothing about a window.
- **No `go.work` and no `libs/core/go/` yet.** There is one Go module, and nothing
  to share. Both come with a second one.

## Consequences

- A change of a screen reaches the desktop app with its next build. The two apps
  cannot drift apart, and the desktop app cannot have a screen of its own without
  a flag in the web app. A product that needs one makes that choice then.
- The web app reads the chosen colors once more when it starts in a browser,
  because a page made ahead knows no reader. That is its only change.
- The desktop app needs the web app, so nobody can choose it alone.
- The documentation of Wails advises addresses with `#` for routers. The shell
  answers each address with the page, so the web app keeps its addresses.
- Icons, installers, signing and updates are named as missing in the README of the
  app. Each needs an account or a decision that a template cannot make.
- `golangci-lint` is GPL-3.0. It is a tool that a developer runs, and no part of it
  is in a project or in its program.

## See

[boundary-enforcement.md](../boundary-enforcement.md),
<https://v3.wails.io/>, <https://github.com/zalando/go-keyring>.
