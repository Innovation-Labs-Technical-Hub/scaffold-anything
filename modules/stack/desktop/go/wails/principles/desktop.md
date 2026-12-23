# Desktop

## The shell is thin

**Rule.** The Go code in `apps/desktop/` opens the window, keeps the session, hands
out the screens and passes requests on. Rules of the business are in the service,
and screens are in the web app.

**Why.** What is decided in two places is decided differently one day. And a fix in
the service reaches everybody at once, while a desktop app waits until its user
installs the next version.

**Checked by.** Review.

## Screens are made in the web app

**Rule.** The desktop app is made from the code of `apps/web/`. It imports none of
its files, and the web app knows nothing of a window. A screen gets no branch for
the desktop: a difference belongs into `apps/desktop/src/`.

**Why.** Everybody who changes a screen changes it for both, and tests it where it
is easy: in the browser.

**Checked by.** `bun run boundaries` (`apps-stay-apart`).

## The session is in the store of the system, and nowhere else

**Rule.** The session is in the Keychain of macOS, the Credential Manager of Windows
or the Secret Service of Linux. A system without one gets no replacement: the
session then ends with the app. No page, log or file ever has it, and the shell
writes no file.

**Why.** Whoever has the session is the user, and any program of the user can read a
file. A page that never had the session cannot lose it to a script.

**Checked by.** `bun run test` (`depguard` and `forbidigo` for the code of every
system, with `lint.ts`), and the tests in
`internal/session/` and `internal/pages/`. That nothing writes the session to a log
or sends it elsewhere is seen in a review only.

## The sandbox of the web view stays on

**Rule.** No code, script or instruction switches off the sandbox in which the web
view runs its pages, or the rule of a system that stands in its way. A system that
asks for a permission gets one for this program alone, from somebody who sees it.

**Why.** A page shows what others have written. If one of them finds a fault in the
web view, the sandbox is what keeps them away from the files of the user.

**Checked by.** The tests in `internal/sandbox/` and of `sandbox-profile.ts`: an app
that cannot have its sandbox says so and ends. The rest in review.

## A page of the app reaches the service, and nothing else

**Rule.** A page has no function of the system, and its policy names no other
website. Another website in the window changes nothing: a change is JSON, and no
request has the name of a website, and only a change begins a session. The screens
do not start in a frame, and none links to another website. Something new gets an address of its own below `/api/` or a package of its
own in the shell, with a test for who may use it.

**Why.** A web page in a window has the reach that the shell gives it. With none, a
script that somebody brought in finds nothing to do. And the shell adds the
session to a request, so it has to know whose request that is.

**Checked by.** `main_test.go` and the tests in `internal/pages/`,
`internal/session/` and `src/`.
