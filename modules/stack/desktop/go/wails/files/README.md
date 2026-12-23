# desktop

The app of Scaffold Sample for Linux, macOS and Windows: a window with the screens
of the web app, and a small program in Go around it, made with Wails 3. It signs in
to the same service and shows the same projects and tasks.

## Run

The app reaches the service through the web app, so start both first: `docker
compose up` for the database and the mail, and `mise run dev` at the root of the
repository. Without mise, set `APP_ORIGINS` to `scaffold-sample://` in the
terminal of `bun run dev`, or nobody can sign in here. Here:

| Command | Does |
| --- | --- |
| `bun run start` | Makes the screens and opens the window |
| `bun run app` | Makes the program for this system, into `dist/` |
| `bun run app:try` | Opens that program and waits until its screens reach the service. Stands in for the web app, so stop that one first |
| `bun run sandbox` | Prints the profile that Ubuntu needs, see below |
| `bun run build` | Makes only the screens. The Go code compiles once they are there |
| `bun run test` | Lint and tests of the Go code, and the tests of `src/`. Needs the screens, so run `bun run build` once before |

Work on a screen in the browser, with the web app: there it changes while you type.
The window shows a change after the next `bun run start`.

**What a system needs.** The lint and the tests need nothing but the tools in
`mise.toml`, and look at the code for all three systems on each of them. The program needs a compiler for C on macOS and Linux, and a web view:

| System | To make the program | To run it |
| --- | --- | --- |
| Linux | `gcc`, `pkg-config`, and the packages `libgtk-4-dev` and `libwebkitgtk-6.0-dev` of Debian and Ubuntu | GTK 4 and WebKitGTK 6.0 |
| macOS | The command line tools of Xcode | Nothing more |
| Windows | Nothing more | WebView2, which Windows 11 has |

**Ubuntu** since 23.10 lets a program lock its pages into a sandbox only with a
profile of AppArmor. Without one the app ends at its start and says so. Give it a
profile once, here in `apps/desktop/`:

```sh
bun run sandbox | sudo tee /etc/apparmor.d/scaffold-sample
sudo apparmor_parser --replace /etc/apparmor.d/scaffold-sample
```

The profile is for the two programs that `bun run start` and `bun run app` make in
this directory, and for no other. It takes nothing away from them, and allows the
one thing that the sandbox is made of. Whoever can change these files gets that
right, too. Some pages advise to switch the sandbox or the whole restriction off:
the first leaves you without protection from a page, the second every program.

`.github/workflows/desktop.yml` makes the program on all three systems and opens it
there when the app changed on `main`, and keeps the programs for you to try. A
machine with macOS costs more in a private repository.

## Where things are

| Path | Holds |
| --- | --- |
| `app.json` | The name of the app, and how the system and the service know it |
| `main.go` | The window, its menu, and that the app runs once. Puts the parts below together |
| `internal/pages/` | Answers the window: the screens, their policy, and the way to the service |
| `internal/session/` | Who is signed in |
| `internal/keychain/` | The store of the system |
| `internal/address/` | Which address of a web app is taken |
| `internal/sandbox/` | Whether the system lets the web view lock its pages in |
| `src/` | How the screens start in the window, and where they keep what they remember |
| `vite.config.ts` | Makes the screens from the code in `apps/web/` |
| `make-app.ts`, `try-app.ts` | Make the program, and open it to see that it works |
| `print-profile.ts`, `sandbox-profile.ts` | The profile for Ubuntu |
| `lint.ts` | Lints the Go code as each system gets it |

## How sign-in works

The window does not load the web app from its website. It has the screens in itself,
and asks for `/api/` at the shell. The shell passes that on to the web app, which
passes it on to the service.

- **The shell keeps the session.** It takes the cookie out of an answer, keeps it in
  the store of the system, and adds it to the next request. A page never gets the
  cookie. The service tells it who is signed in, with a part of the cookie that is
  worth nothing alone.
- **Only the pages of the app may use it.** They do not start in a frame. Nothing in
  the app leads to another website, but Wails cannot keep the window from going to
  one. So the shell takes a change only as JSON and without the name of a website:
  what a page of another website sends always lacks one of the two. Send a change
  through the client of the contract, which does this by itself.
- **A Linux without a Secret Service**, such as one without a desktop environment, has
  no such store. The app then works and writes a warning, and the user signs in
  again after each start.
- **The app names itself** as `scaffold-sample://` in the header `expo-origin`. The
  service takes a change from it because `APP_ORIGINS` in `mise.toml` has that name.
  This opens nothing to websites; the README of the service says why.
- **Links in mails open the web app** in the browser. The user confirms the address
  there, comes back and signs in.

## Make it for others

1. In `app.json`, put your own identifier in place of
   `com.example.scaffoldsample.desktop`. The system finds the session and the
   settings by it, so do not change it after the first release.
2. Set `APP_ORIGINS=scaffold-sample://` for the service where it runs.
3. Set `WEB_ORIGIN` to the address of the web app, and run `bun run app` on each
   system: a program is made on the system it is for. The address has to be
   `https://`, or the app does not start. It becomes a part of the program, so it is
   no place for a secret.
4. For Ubuntu, let the package bring the profile along. For a program at this place,
   `bun run sandbox /usr/bin/scaffold-sample` prints it. The package puts it into
   `/etc/apparmor.d/` and loads it with `apparmor_parser --replace`. Install the
   program where only an administrator can change it.

Not here yet: an icon, installers and packages, signing for macOS and Windows, and
updates. <https://v3.wails.io/guides/installers/> and
<https://v3.wails.io/guides/updater/> show how Wails does them. Until a program is
signed, macOS and Windows warn whoever opens it.
