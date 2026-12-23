## Why

The generated app runs only from its sources on the machine of a developer.
A product needs a way into production, and a pipeline that says whether a
change may go there.

## What Changes

- An image for the service and one for the web app, and a Compose profile that
  starts both with a migrated database.
- Entries and configuration for Cloudflare Workers. The web app reaches the
  service through a binding, and the service reaches PostgreSQL through
  Hyperdrive.
- The check of the project bundles both Workers, without an account.
- Workflows for GitHub Actions: every check, and the browser tests against the
  built images. They stop with instructions while the lock file is missing.

## Capabilities

### New Capabilities

- `typescript-deployment`: how the generated apps and services run in
  production, and what CI checks before.

## Impact

`stack.service.ts.hono`, `stack.web.ts.react-start`, `ecosystem.ts` and
`base`; Wrangler joins the catalog; this repository's CI follows the generated
README once with real containers.
