# Report: default back end and web

Date: 2026-12-23. Branch `default-typescript`, phase 02 of the roadmap.

## Outcome

`scaffold new shop --default` writes a TypeScript back end and a web app. A
person who follows the generated README gets a running app in which a user can
create an account, confirm it by mail, sign in and work. The project's own
check passes, and it fails for each border that was broken on purpose.

It is merged. The [first CI run](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/actions/runs/51285688043)
followed the README with real Docker: setup, `docker compose up`,
`mise run check` and the browser tests in development passed. The images were
built, and their containers became healthy. The browser tests against them did
not start: servers of the browser tests in development still ran and held port
3001. That was a fault of the template, and is fixed. The images are proven once
`cargo xtask images` passes in CI.

## Acceptance criteria

| Criterion | How it was checked | Result |
| --- | --- | --- |
| README commands start the API and the web app, and the web page signs a user in | An independent reader followed the README alone, with PostgreSQL and Mailpit started from binaries in place of the containers. Browser tests: 10 of 10 in development, at desktop and phone width | Met |
| ... with `docker compose up` | The first CI run, in development | Met |
| The built images, beyond the criterion | They build and become healthy in CI. Before that, every instruction of both Dockerfiles ran in the real pinned base image under bubblewrap; the results were started like the Compose profile does, and passed the browser tests, 10 of 10 | **Open** until the browser tests pass against them in CI |
| `mise run check` passes in the generated project | `cargo xtask combinations` for every tested combination; the reader ran it with mise in two projects | Met |
| A cross-module import and a raw database import fail the boundary check | `xtask/tests/generated/workspace.rs` | Met |
| The isolation suite fails without the tenant filter, and row-level security still refuses | `xtask/tests/generated/tenancy.rs` removes each wall in turn; the suite fails for that wall only. The second wall is tried with a role that owns no table and is no superuser | Met |
| No sample spelling and no name of the source in the output | Leftover search, hygiene check, and a search by hand | Met |
| `THIRD_PARTY_NOTICES.md` records the copy and its license | Section "Contribution of the owner" | Met |

The generated project also has Workers configuration. Both Workers were bundled
without an account and ran in the local Workers runtime against PostgreSQL and
Mailpit: browser tests 10 of 10.

## What was taken from the source

No file was copied unchanged. The function that declares tables of a tenant,
the scoped door to the database and the structure of the isolation suite were
written again for PostgreSQL. The five points of the gate passed before that:
license by decision 0022; gitleaks 8.30.1 over the history of the paths (16
commits) and of the whole source (82 commits) without a finding; no personal
data or local paths; no third-party material; only parts marked "Taken". The
record is in `.design/default-typescript-template.md`.

## What the independent reader found

A subagent that wrote none of the code used the generated project as a new
user, and then attacked it. A second round attacked the fixes.

| Round | What it proved | State |
| --- | --- | --- |
| 1 | **High:** the founder of a workspace who had been removed came back as its owner with the next sign-in | Fixed |
| 1 | **High:** code in a module could turn a condition into raw SQL and cross both tenant walls, or declare the table of somebody else again and read password hashes. No request could trigger it | Fixed: the database library takes only its own expressions and the tables the service lists |
| 1 | **High:** settings, the network and other modules could be reached through parts of Hono, the contract, declared globals, and files that a check passed over | Fixed, each with a test that tries it |
| 1 | The instructions for adding a module and for removing the sample failed as written; clicks were lost while a page loaded; an older reset link outlived a new password; smaller items | Fixed. Both instructions were then followed literally twice, by the implementer and by the reader |
| 2 | The fixes hold. **New:** a zero byte in a sign-up told whether an address has an account; the contract could hand the network on; a name could be stored longer than allowed | Fixed |
| 2 | Ordinary code was refused without a reason: converted and named expressions, JSON values with a form of their own, documents and snapshots in a module | Fixed |

The fixes of round 2 were not read by the reader again. Each has a test.

Known and left as they are:

- All modules run in one process, so the checks do not hold an author who hides
  what the code does. The principles of the project say so.
- When Better Auth refuses a change of the workspace, it also clears the one the
  session was in. The user gets no data until they choose one or sign in again.
- Sign-in attempts are counted by address of the client, not by account. The
  tech lead confirmed it: counting by account would let anybody lock somebody
  else out. The generated README says so.
- Several reset links used in the same instant can all work. Their owner is the
  only one who has them.
- A path alias in a `tsconfig.json` is refused, because the boundary check
  would not follow it.

## What changed in the design, and why

- **Lock file of a set that is no stored combination** (decision 0025), as the
  tech lead decided.
- **Packages are called `@repo/...`** (decision 0026): a name that
  follows the project would change the format of its code.
- **No ESLint.** Biome's rules, two GritQL plugins and one script keep every ban.
- **No Vite plugin of Cloudflare.** Its version 2 does not read the Wrangler
  configuration. The Worker is a second server bundle.
- **No question about the place to run.** Every project has both, since the
  check proves both without an account.
- **Hyperdrive without its cache**, or an ended session could still be served.
- **Telemetry is off** in generated projects, for every tool that has any.
- **Borders at run time.** The database library checks what types and lint
  cannot see. The cost: a column has no default that code computes.
- **CI.** A second job follows the generated README with real containers.

## Not proven

- A sign-in from the built images with Docker, and the workflow of a generated
  project on GitHub.
- A deploy to Cloudflare: Hyperdrive itself, mail over TLS, limits of a plan.
- Windows and macOS.

## Questions, answered

1. Decision 0026 is accepted.
2. Wrangler stays. Its successor `cf` comes when its documentation makes it the
   way to go.
3. The 376 kB (compressed) the browser loads first are accepted for now. They
   are measured again when Astryx leaves beta.
4. Sign-in attempts stay counted by address.
