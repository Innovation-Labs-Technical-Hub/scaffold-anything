# 0027. Apps outside the browser use the session of the web app

- Status: Proposed, for the tech lead to confirm
- Date: 2026-12-23

## Context

The API takes a request that changes something only from a page of the web app:
the browser puts the page's origin into a header no page can change. A mobile
and a desktop app have no origin, so they were refused.

Better Auth documents two ways for such apps. With its plug-in for Expo, the app
keeps the session cookie in the secure store and names itself in the header
`expo-origin`; the server plug-in puts that into `origin` when a request has
none, and the scheme of the app is a trusted origin. Bearer tokens are for
clients that cannot handle cookies.

The server plug-in brings more than this needs: an endpoint that starts a
sign-in with another provider, the scheme of Expo Go in development, and, when a
link is confirmed with a trusted app as its target, the session cookie as a part
of that address. Any app on a phone can claim a scheme and read such an address.

## Decision

- Apps use the session cookie, as the web app does, and call the same address:
  the web app passes `/api/` on. The service gets no public address.
- The mobile app uses the client of Better Auth for Expo as documented. The
  service does the one thing of the server plug-in that this needs: without an
  `origin`, an app named in `APP_ORIGINS` counts as the web app.
- `APP_ORIGINS` is empty unless a project has such an app. It takes schemes of
  apps only, compared as a whole.
- Trusted origins of Better Auth stay the web app alone. Links in mails open the
  web app, and none can lead into an app.

## Why it is safe

- A request with `origin` is judged by it alone, and browsers send it with every
  request that changes something, also as `null`.
- A page that adds `expo-origin` makes its browser ask first. The service answers
  no such question, and sends no header that would allow it.
- The header proves nothing about who sends it: any program can. It protects a
  browser that holds somebody's session, and a program outside the browser has no
  session but its own.

## Consequences

- An app that sends its session somewhere else, or keeps it in a file, is not
  helped by any of this. The secure store is the app's part.
- Sign-in with Google and the like in an app needs the server plug-in, and with
  it a new look at addresses that carry a cookie. App links that the system
  verifies (`https://`) are the way then, not a scheme.
- Better Auth switches its own origin check off when it finds a test. The service
  says that it is on, so that tests see what users get.

## See

[boundary-enforcement.md](../boundary-enforcement.md), and
<https://better-auth.com/docs/integrations/expo>.
