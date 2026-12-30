# Contributing

Read [`AGENTS.md`](AGENTS.md) first: it is the short guide for people and
coding agents alike. The full rules are in [`.principles/`](.principles/README.md).

## Tools

| Tool | Version | How |
| --- | --- | --- |
| Rust | from `rust-toolchain.toml` | `rustup` installs it on first use |
| cargo-deny | 0.22.3 | `cargo install --locked cargo-deny@0.22.3`, or the release archive from its GitHub releases page, verified against the published SHA-256 |
| Node.js | 24 | for the OpenSpec CLI, the documentation site and the checks of generated projects |
| Bun | from `modules/ecosystem/ts/contrib/mise.toml` | for generated projects with TypeScript; its release archive, verified against the published SHA-256 |
| Go, golangci-lint | from `modules/ecosystem/go/contrib/mise.toml` | for generated projects with a desktop app; their release archives, verified against the published SHA-256 |
| PostgreSQL | 18 | for the tests of generated projects, at the address in `TEST_DATABASE_URL`, with a role that may create databases and roles. Without the variable: `postgres:postgres` at `127.0.0.1:5432` |
| OpenSpec CLI | from `package-lock.json` | `npm ci --ignore-scripts` at the root |
| Documentation site | from `docs/package-lock.json` | `npm ci --ignore-scripts --prefix docs` at the root |

The spikes under `spikes/` need their own toolchains (Go, Java, Python with
`uv`, Node.js); each spike's README says which.

## Checks

```sh
cargo xtask check
```

runs every step below, in this order, and CI runs the same command. Each step
can run alone, for example `cargo xtask clippy`.

| Step | Fails when |
| --- | --- |
| `hygiene` | a file is too long, has a local path or another trace of a machine |
| `fmt`, `clippy`, `test`, `deny` | the Rust code or its dependencies have a problem; warnings are errors |
| `agents check` | agent files differ from their source |
| `spec` | a spec or an open change is not valid |
| `scenarios` | a scenario has no test that names it |
| `boundaries` | an engine crate uses a clock, files, a process or a crate it may not |
| `docs` | the documentation site cannot be built, a page of it has a link that leads nowhere, also into this repository, or a quoted message is wrong or a problem message has no entry |
| `catalog` | a module breaks a rule, a version is not pinned, an option is not tested |
| `matrix` | a combination the questions allow does not compose |
| `golden` | generated output changed; accept it with `cargo xtask golden update` |
| `combinations` | a generated project fails its own checks; needs the npm registry, the Go module proxy, Bun, Go, golangci-lint, PostgreSQL and Docker Compose 2.24 or newer |

After a change of a `package.json` in `modules/`, run `cargo xtask locks
update`. To work on the TypeScript sources with an editor and their own
tools, write a sample project with `cargo xtask sample defaults <directory>`
and install it.

Two tasks use a running project in a real browser and are not part of
`cargo xtask check`: `cargo xtask browser <project>` for development and
`cargo xtask images <project>` for the built images, started with
`docker compose --profile app up --build --wait`. The first one starts the app
itself and checks that it ends again, so nothing may run on ports 3000 and
3001. CI runs both.

`cargo xtask restarts <project>` is not part of it either: it needs a project
that is set up and an empty PostgreSQL server, such as its containers, and
nothing on ports 3000 and 3001. It runs `bun run dev`, changes files and expects
the service to restart. CI runs it on Linux, macOS and Windows.

The mobile and the desktop app are proven on their systems by
`.github/workflows/platforms.yml`, which runs every night on `main` and when
somebody starts it. The iOS app is built and never opened, and no real phone is
used.

GitHub often has no macOS runner to give. A run in which a job got none does not
pass. Its last job, `runners`, when it gets a runner itself, names such a job in
the summary as not tested: that is no fault of the code. Run those jobs again
with `gh run rerun <id> --failed`.

Some tests run only on Linux: those in a pseudo-terminal, and those that fill a
small file system of their own.

## Documentation site

The site is in `docs/`. Edit the pages in `docs/pages/`; a line
`<!-- generated: name -->` is where `cargo xtask docs` puts a part written from
the source. The pages it writes into `docs/src/content/docs/` are not committed.
A link to another page starts with `/scaffold-anything/`. To read the site in a
browser, run `cargo xtask docs`, then `npm --prefix docs run preview`.

`cargo xtask docs browser` builds the site and reads every page in Chromium:
requests, search, a screen 360 pixels wide and the keyboard. It is not part of
`cargo xtask check`; CI runs it. It needs the browser once:
`npm --prefix docs exec -- playwright install chromium`.

`.github/workflows/publish-docs.yml` publishes the site at
<https://innovation-labs-technical-hub.github.io/scaffold-anything/> after `ci`
has passed on a push to `main`, unless it has passed on a newer one by then.
Nobody publishes it by hand. The repository needs GitHub Pages switched on,
with GitHub Actions as the source; without that, the job `deploy` fails and
nothing else does. To try a failed publication again, run all of it again with
`gh run rerun <id>`: what it built is kept for one day only.

The site shows `main` and names the version in `Cargo.toml`. A pull request that
changes something offered marks it as "not released yet" on its page until it is
released. A generated page cannot be marked by hand: put the note in the
hand-written part of the home page, `docs/pages/index.md`, and name there the
change and the generated pages it affects. The release removes the note.

## Releases

A person releases; nothing does it on its own.
`.github/workflows/release.yml` makes a prerelease for testers when a tag
`v<version>` is pushed, and refuses a commit that is not proven.

1. Set the version of the workspace in `Cargo.toml`, update `Cargo.lock` with
   `cargo update --workspace`, remove the "not released yet" notes of the
   documentation site and of `README.md`, and merge that. The same change writes
   what is new for a user into `xtask/src/release/news.rs`, under this version and
   with its tests: the page of the release then has a part "New in", and without
   an entry for the version it has none, which no check reports. From then until
   the release is published, the site names this version and its link to that
   release is dead. That is accepted: `release.yml` publishes it only after it has
   built the archives, some time after the tag is pushed.
2. Name the commit to release, once, and use that name below. `main` can move
   between two steps:
   `git fetch origin && commit=$(git rev-parse origin/main)`.
3. Wait for `ci` to pass on it:
   `gh run list --workflow ci.yml --commit "$commit"`. A merge while it runs
   cancels it, and the gate then refuses the commit. Start a cancelled run again
   with `gh run rerun <id>`, once no newer run of `ci` on `main` is going: the
   two share a group, so the one started later cancels the other.
4. Ask the gate what still holds the commit back:
   `cargo xtask release gate "$commit"`. It names every page that still says
   "not released yet", and every text of the catalog and the command that does.
   It also names the jobs of `platforms.yml` that do not count, because all they
   prove is held back. No option is held back, so it names none.
5. The newest run of `platforms.yml` on your commit has to have passed every job
   that counts, whether a night or a person started it:
   `gh run list --workflow platforms.yml --commit "$commit"`. If a job of it got
   no runner, run it again (`gh run rerun <id> --failed`), once no newer run of
   `platforms` on `main` is going. If there is no run, start it for every system:
   `gh workflow run platforms.yml --ref main`. It runs what `main` is at that
   moment, so check that the new run is on your commit, and wait for it:
   `gh run list --workflow platforms.yml --commit "$commit"`. If it is not
   listed there, `main` has moved: push a branch at your commit
   (`git push origin "$commit:refs/heads/release-<version>"`) and start the
   workflow with `--ref release-<version>`.
6. Check once more, tag the same commit and push the tag:
   `cargo xtask release gate "$commit" && git tag v<version> "$commit" && git push origin v<version>`.
   The gate reads only the runs of that commit and files as they are in it: the
   workflow, the catalog, the texts of the command and the pages of the site.

A pull request that changes how a release is made builds and checks every
archive without publishing anything. `cargo xtask release` lists its steps.

## Changes

1. Behavior starts as an OpenSpec change under `openspec/changes/`.
2. Tests come before the code that makes them pass.
3. One logical change per commit, in conventional commit format.
4. A new Rust dependency needs a reason in its commit message and must pass
   `cargo deny`.
5. Third-party material is listed in
   [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) with its source and
   license.

## License

By contributing you agree that your contribution is licensed under the
[MIT License](LICENSE) of this repository.
