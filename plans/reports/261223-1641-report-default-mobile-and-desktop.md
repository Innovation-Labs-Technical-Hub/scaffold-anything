# Report: default mobile and desktop

Date: 2026-12-23. Branch `default-mobile-desktop`, phase 04 of the roadmap.

## Outcome

The mobile app (Expo) and the desktop app (Wails 3) exist as modules. In a
project with web, mobile and desktop, both sign in to the same local API as the
web app and show the same projects and tasks. The check of such a project passes
here.

Both options are **held back**: `scaffold` does not offer them yet. Nothing here
could run on Android, iOS, macOS or Windows. `.github/workflows/platforms.yml` does
that. It ran once on `main`: the desktop app passed on macOS and failed on Windows
and Ubuntu, Android failed before the app was built, and no runner took the job for
iOS. "First run on real systems" below says why, and what changed. The changes have
not run there yet, so none of the four acceptance criteria is fully met.

`scaffold new shop --default` still means API and web, as before.

## Acceptance criteria

| Criterion | How it was checked | Result |
| --- | --- | --- |
| The mobile app runs in Expo Go against the local API | Not in Expo Go: this machine has no emulator and no phone. Instead: tests of the screens and the sign-in, the bundles for Android and iOS, and the Maestro flow against the web output of Expo with the real API, which completed. The web output is no proof for a device | **Open** |
| The desktop app opens the same screens | A real window on a virtual display, with the real API: sign up, sign in, work, archive, sign out, and still signed in after a restart. The window was built with the experimental `purego` backend of Wails, because the development files of GTK are missing here. The program users get is built with cgo | Met here in part; **open** for the real program |
| The Maestro sign-in flow passes on an Android emulator in CI | The job ran and found no emulator; the app was not reached. The flow passes the syntax check of Maestro, and tests compare its app and its fields with the app | **Open** until `platforms.yml` runs |
| The iOS app builds on a macOS runner | The job is written. No runner of GitHub took it | **Open** until `platforms.yml` runs |
| The desktop binary is produced for three platforms | The job is written, for Ubuntu 24.04, macOS 26 and Windows 2025. It also opens each program and waits until its screens reach the service. That command was tried here with programs that work, stop and are missing | Met on macOS; **open** on Ubuntu and Windows |

## What the project checks of itself

- **API client.** One client, made from the contract, serves the three apps. A test
  compares its calls with the routes of the service.
- **Sign-in.** Both apps use the session cookie. They name themselves in the header
  `expo-origin`, and the service takes that only from names in `APP_ORIGINS`,
  which is empty in a project without such an app. The service still sends no
  header that lets a website in. Tests cover both, and the reader tried about
  twenty variants.
- **Where the session is.** In the Keychain or Keystore through
  `expo-secure-store`, and for the desktop in the store of the system through
  `go-keyring`. No page of the desktop app gets the cookie. Without a store, the
  desktop session ends with the app.
- **Borders.** Each rule has a test that breaks it: layers of the mobile app, the
  way to the service, the secure store, apps that import each other, Wails and
  the store in one package each.
- **Links in mails** open the web app. A link into the app is refused on purpose,
  because any app can claim a scheme.

## What the independent reader found

A subagent that wrote none of the code followed only the README of a new project,
and then attacked it. With mise, the README worked: 23 of 23 tasks of the check and
10 of 10 browser tests.

| What it proved | State |
| --- | --- |
| **High:** a website that got into the window of the desktop app could archive a project and sign the user out, because the shell added the session to every request | Fixed, and tried again in the real window: every change was refused, and the app still worked. A rule on `Origin` alone would not have helped, because WebKitGTK leaves that header out |
| Without mise, neither app could sign in, because `APP_ORIGINS` is only in `mise.toml` | Fixed in the instructions: the README says which settings a terminal needs |
| The rules for apps could be passed with `globalThis.fetch`, `expo/fetch`, `sendBeacon`, a module of the phone by its name, and shared code | Fixed. Every way it named is refused, except code that silences the lint with a reason or hides in a generated file. The principles say that the rules stop mistakes, not an author who hides something |
| The rules for Go did not see files for other systems | Fixed: the shell is linted for the three systems on each of them, and a file that no program uses is refused |
| A sign-out that failed said nothing, on the web too | Fixed |
| A password stayed in memory for minutes after signing in on the phone | Fixed |
| The instructions for removing the sample left three failures, and those for a phone without a cable did not work | Corrected. The removal was then followed as written, and the check passed. The steps for a phone were not tried, for want of one; that includes the settings file they name |

In a second round the reader attacked the fixes. No change that a website sent got
through, and the app worked normally. They still found:

| What it proved | State |
| --- | --- |
| **High:** a website in the window could replace the session with one of its own, through the link of a mail, which is a read | Fixed: a session begins only with a change the app sent. Tried again in the real window |
| **High:** a website could show the app in a frame, and have the user click in it | Fixed: the screens do not start in a frame. A policy in the header was not enough, because WebKitGTK does not read it there; the real window showed that, a test of the header would not have |
| A comment that calls a file generated switched the Go lint off; `fetch` passed in a new directory; so did importing everything of `react-native` under one name | Fixed |
| A picture could not be added to the mobile app; with an address for a phone, five of its tests failed | Fixed |
| Ordinary use of `window`, and a Go test that writes a file, were refused | Fixed |

No screen of the app leads to another website, so a user had no way into these
cases that we know of. The fixes of the second round were not read by the reader
again. Each has a test, and the two about the window were tried in it.

## What changed in the design, and why

The tech lead has accepted the three decisions.

- **0027, sign-in outside the browser.** The apps talk to the address of the web
  app, so the service gets no public address. The server plug-in of Better Auth
  for Expo is not used: it can put the session into the address of a link.
- **0028, mobile app.** Four layers in each feature, as the owner asked. React and
  Tailwind have a second version for this app: React Native needs exactly React
  19.3.0, and NativeWind 4 needs Tailwind 3.
  The catalog says when each goes: Tailwind when NativeWind 5 is stable, React when
  React Native takes the version of the web app.
- **0029, desktop app.** It is the web app, built a second time as pages that need
  no server. A shared package would have taken the screens out of the web app. The
  web app reads the chosen colors once more at its start; that is its only change
  for this.
- **Held back.** An option can be in the catalog and in the tests without being
  offered. It is offered when `platforms.yml` has passed. Until then somebody starts
  that workflow by hand; it gets its nightly schedule when the options open.
- **No `libs/core/go/` and no `go.work` yet**, because there is one Go module and
  nothing to share.
- **A change is always JSON**, also an empty one, and a session begins only with
  one. The desktop app knows its own pages by it. Wails 3.1.0 cannot keep a window
  from going to another website, so the shell has to protect the session itself.

## What the checks said

The code of the apps is commit `0e4a94c`. On exactly that code
every step of `cargo xtask check` passed: hygiene, fmt, clippy, test, deny, spec,
scenarios, boundaries, catalog, matrix, golden, agents check and combinations. The
steps ran one by one, with `test` and `combinations` side by side. The last step
creates and checks the tested projects, 80 tests in all.

A later commit accepts the decisions, starts `platforms.yml` by hand only, and
writes the end of the second versions into the catalog. For it, the steps it touches
ran again: hygiene, fmt, spec, scenarios, catalog, matrix, golden, agents check and
test. No generated file changed, so the combinations were not run again.

An earlier run failed in one of those tests, because golangci-lint refuses to run
twice at once on one machine. The lint of the shell now waits for the other run.

On the same code, a person's way through the desktop app was repeated in a real
window: sign in, open a project, archive it, sign out. The database showed the
archived project. The ten browser tests of the web app passed as well, at the size
of a phone and of a desktop.

Six tests did not run: those of `cargo xtask browser`, which start the containers of
a project. There is no Docker here, and CI runs them. The browser tests above used a
PostgreSQL and a Mailpit without containers instead.

Screenshots are outside the repository, in `shots/` of this task's work directory
in the cache.

## Not proven

- Anything on a real Android, iOS or Windows, as above. For the desktop also
  whether the web views of macOS and Windows send what WebKitGTK sends. If not, the
  sign-in fails there visibly, and the log says why.
- That nothing in the Go code writes the session to a log or sends it elsewhere. No
  rule checks this; the principles of the project leave it to review.
- That the sandbox of WebKitGTK starts on Ubuntu 24.04 with the profile.
- That the Android emulator of a developer on macOS reaches the web app: Vite may
  listen on another address there.
- That other programs of the same user cannot read the session from the Keychain of
  macOS without being asked.
- Whether React Native sends the session along when an answer leads to another
  host. The web app never sends one there.
- `expo-doctor` passes 18 of its 20 checks. The other two are about patch releases
  younger than three days, and packages that Bun links twice.
- The documentation of NativeWind names SDK 57 as the newest it supports. It works
  here with SDK 58 in the tests and the bundles.
- Updates, installers, icons and signing of both apps are not there. Their READMEs
  say so.

The Android job accepts no license. It uses what the image of the GitHub runner has
already accepted. For a build on this machine these packages are missing:
`libgtk-4-dev`, `libwebkitgtk-6.0-dev` and `pkg-config`, and the SDK of Android,
whose licenses only the owner can accept.

## Text for agents in web pages

Some documentation pages of Expo ask an agent to run a command of theirs and to send
feedback, and those of Maestro to send the goal of the user to an address of theirs.
Neither was done.

## First run on real systems

`ci` on `main` failed as well, in "a forgotten password is replaced with the link
from the mail". **No change of this branch caused it.** The test clicks "Forgot your
password?" and fills in the address at once. The page before has a field with the
same label, and stays until the next page is loaded. When that takes a moment, the
address lands in the old field, the new form stays empty, and nothing is ever sent.
With the page delayed by 0.4 seconds, the test fails in this way every time, at both
sizes, and so does the same step against the web app of `2179cbb`. The run kept no
trace, so what happened in it is inferred from this. The limit for attempts is ruled
out: it ends after 60 seconds, and the test went on for 88. The test now waits for
the page it asked for, and passes with the same delay. A user is not affected.

| Fault on a real system | Cause | What changed |
| --- | --- | --- |
| Ubuntu 24.04: the program ends with a trace | The system refuses the sandbox of WebKitGTK to a program without a profile of AppArmor | The app names the reason and ends. `bun run sandbox` prints a profile for this program alone, the README says how to load it, and the workflow does it. The sandbox stays on |
| Windows: a test wants `text/javascript` | Go asks the system for types, and any program there can change the answer | The shell has its own types. A file of another kind is found by the tests. No other Go code of the templates asks the system |
| Android: `Unknown AVD name [phone]` | The two tools looked for the device in different places | They are told one. An emulator that ends now fails the step at once, with its log |
| iOS: no runner | Capacity of GitHub | Nothing |

`platforms.yml` takes the systems to run on, such as `linux windows`, and refuses a
name it does not know.

What was tried here: the profile with the parser of AppArmor, the steps of the
workflows with stand-ins for the Android tools, and the desktop app in a real window
again. The changes are commits `9bb15d3` for `ci` and `05eb9c3` for the
systems. Every step of `cargo xtask check` passed on the second, with 83 tests on
generated projects, and so did the ten browser tests of the web app in development.
**Not proven** until the next run: that the profile is enough on Ubuntu, and
everything after the start of the emulator.

## Development database

Three things of another piece of work were in the development database of this task:
the database `accounts`, the role `accounts` and the table `public.schema_migrations`.
Nothing here had made them. The tables of the database had no rows, and the table
held only the number of a migration. Exactly these three were removed, and a query
afterwards found none of them. No test of this work was affected.

The database, the forwarder on port 5432, Mailpit and the servers of the apps are
stopped.

## Answered

1. Decisions 0027, 0028 and 0029 are accepted as written.
2. The second versions for the mobile app stay for now, and the web app does not
   wait.

## Open

`platforms.yml` has to run again, on the four systems that have not passed.
