# scaffold-anything

Project scaffolding, anything, any stack, anywhere.

`scaffold` is a Rust command line tool that asks what you want to build and
creates a monorepo for it: back ends in TypeScript, Go, Rust, Java or Python,
web, desktop and mobile apps, containers, infrastructure code, and the
principles, design records, specs and agent files that keep the project
coherent.

**Status:** early. Today it creates a back end in TypeScript (Hono on Bun,
PostgreSQL, Drizzle, Better Auth) and a web app (React, TanStack Start,
Tailwind, Astryx) where a user can sign in, in a repository with principles,
design records, specs, agent files and its own checks. It also creates a mobile
app (Expo) and a desktop app (Wails), alone or together, each with the back end
and the web app. The iOS app was built and never opened, and no real phone was
used: see [what was not tried](#what-was-not-tried-with-the-apps). The other
stacks arrive one tested stack at a time; what is not tested is not offered. To
try it, [download a release for testers](#download) or
[build it from source](#try-it-from-source).

The mobile and the desktop app are not released yet: release 0.0.3 refuses them,
so until the next release, [build from source](#try-it-from-source) for them.

**Documentation:** <https://innovation-labs-technical-hub.github.io/scaffold-anything/>

## Download

A release for testers is a prerelease under
[Releases](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/releases),
with one archive for each of Linux, macOS and Windows on x86_64 and aarch64, and
beside each a CycloneDX list (`.cdx.json`) of the libraries in it.
The builds are not signed or notarised, so macOS may block the program and
Windows may warn about it or block it. For Windows, see
[below](#if-windows-stops-the-program); for macOS, the page of a release.
Download the archive of your system and `SHA256SUMS` into one directory, then
check the archive:

```sh
# Linux
sha256sum --check --ignore-missing SHA256SUMS
# macOS
shasum --algorithm 256 --check --ignore-missing SHA256SUMS
```

```powershell
# Windows, with the name of the archive you downloaded, without `.zip`
$name = "scaffold-<version>-x86_64-pc-windows-msvc"
$archive = "$name.zip"
(Get-FileHash $archive).Hash -eq ((Select-String -SimpleMatch $archive SHA256SUMS).Line -split " ")[0]
```

Linux and macOS say `OK` after the name; Windows says `True`.

Then unpack the archive. It holds one directory of its own name, and the command
in it is not on your `PATH`, so run it by its path:

```sh
# Linux and macOS, with the name of the archive you downloaded, without `.tar.gz`
name="scaffold-<version>-x86_64-unknown-linux-musl"
tar -xzf $name.tar.gz
./$name/scaffold --version
```

```powershell
# Windows
Expand-Archive "$name.zip" -DestinationPath .
& "./$name/scaffold.exe" --version
```

The page of a release lists the combinations that were tested.

### If Windows stops the program

This has not been tried: nobody has seen Windows warn about this program or block it. Microsoft says
what Windows does with a program that is not signed, as this one is:

- SmartScreen checks downloaded files. For one without a signature and without a record of safe
  downloads it warns with "Windows protected your PC", and you have to choose Run anyway before
  the program runs; the policy of an organisation can prevent that
  (<https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation>).
  Only do that for a download whose check said `True`.
- Smart App Control, where it is on, blocks an unsigned program that Microsoft's service cannot
  tell to be safe, and there is no way to let one program through
  (<https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions>).
  Leave it on: a computer with it may not run this program.

### What was not tried with the apps

The checks of this repository use the mobile app on an emulator of Android and build it for iOS.
The iOS app was built and never opened, and no real phone was used. The desktop app is made and
opened on Linux, macOS and Windows until its screens reach a stand-in for the web app. It was also
used by hand with an account on Windows; on Linux and macOS nobody signed in. Neither app was signed
with a publisher's key or put into a store.

### What a project needs

`scaffold` itself needs none of these; setting up and running a project does. The versions are those
the project names in its `mise.toml`, and [mise](https://mise.jdx.dev) can install all but Docker.
Instead of Docker you can name your own PostgreSQL and mail server in the settings of the project.
The mobile and the desktop app also need what their systems build with, such as Android Studio,
Xcode or the web view of Linux, which `mise.toml` does not install. `apps/mobile/README.md` and
`apps/desktop/README.md` of a project name it.

| Combination | Tools |
| --- | --- |
| `back-end`, `defaults`, `mobile`, `tenants` | Node.js 24.23.0, Bun 1.4.4, Docker with Compose 2.24 or newer |
| `apps-tenants`, `desktop` | Node.js 24.23.0, Bun 1.4.4, Go 1.27.5, golangci-lint 2.16.0, Docker with Compose 2.24 or newer |
| `apache`, `baseline`, `proprietary` | Node.js 24.23.0 |

### Create a tested combination

Without options, `scaffold new <directory>` asks its questions. The names of the combinations are not
arguments of the command: to create a listed one, run its command below, where `scaffold` stands for
the path of the command you unpacked.

An answers file is TOML. It has to hold `schema = 1`, the number of its format; every other key
answers a question, and what is left out takes its default. The project is named after its
directory. Keep the file outside that directory: a new project goes only into a new or empty
directory, or a fresh Git repository.

Every default, for `defaults`:

```sh
scaffold new shop-defaults --default
```

Save as `tenants.toml`, for `tenants`:

```toml
schema = 1

[service.api]
tenancy = "shared-schema"
```

```sh
scaffold new shop-tenants --answers tenants.toml
```

Save as `back-end.toml`, for `back-end`:

```toml
schema = 1

platforms = ["backend"]
```

```sh
scaffold new shop-back-end --answers back-end.toml
```

Save as `mobile.toml`, for `mobile`:

```toml
schema = 1

platforms = ["backend", "web", "mobile"]
```

```sh
scaffold new shop-mobile --answers mobile.toml
```

Save as `desktop.toml`, for `desktop`:

```toml
schema = 1

platforms = ["backend", "web", "desktop"]
```

```sh
scaffold new shop-desktop --answers desktop.toml
```

Save as `apps-tenants.toml`, for `apps-tenants`:

```toml
schema = 1

platforms = ["backend", "web", "mobile", "desktop"]

[service.api]
tenancy = "shared-schema"
```

```sh
scaffold new shop-apps-tenants --answers apps-tenants.toml
```

Save as `baseline.toml`, for `baseline`:

```toml
schema = 1

platforms = []
```

```sh
scaffold new shop-baseline --answers baseline.toml
```

Save as `apache.toml`, for `apache`:

```toml
schema = 1

platforms = []

[project]
license = "apache-2.0"
```

```sh
scaffold new shop-apache --answers apache.toml
```

Save as `proprietary.toml`, for `proprietary`:

```toml
schema = 1

platforms = []

[project]
license = "proprietary"
```

```sh
scaffold new shop-proprietary --answers proprietary.toml
```

## Try it from source

```sh
cargo run -p scaffold-cli -- new ../demo             # asks
cargo run -p scaffold-cli -- new ../demo --default   # does not ask
cargo run -p scaffold-cli -- new ../demo --dry-run   # writes nothing
cargo run -p scaffold-cli -- doctor ../demo          # checks a project
```

It writes only into a new or empty directory, or into a project it created
itself, and never over a file you changed.

## Where to look

- [`.principles/`](.principles/README.md): the rules, with why and how each
  is checked.
- [`.design/`](.design/README.md): how the engine works, the generated
  layout, the [stack catalog](.design/stack-catalog.md) and the
  [decision records](.design/decisions/README.md).
- [`openspec/specs/`](openspec/specs): the behavior, as requirements and
  scenarios.
- [`spikes/`](spikes): three experiments that back the design with running
  code.
- [`modules/`](modules) and [`catalog/`](catalog): what a project is made of.
- [`plans/`](plans): the roadmap.

## Build and check

```sh
npm ci --ignore-scripts   # once, for the OpenSpec CLI
npm ci --ignore-scripts --prefix docs   # once, for the documentation site
cargo xtask check         # every check
```

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for the tool versions.

## License

[MIT](LICENSE). Projects generated by the tool belong to their users; see
[`.design/licensing.md`](.design/licensing.md).
