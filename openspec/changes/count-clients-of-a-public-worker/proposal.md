## Why

On Cloudflare Workers the service took the address of a client from
`x-client-address`, which the web app in front of it sets. A project with only a
back end got the same setting, and there nobody sets that header but the client.
Once such a Worker has an address, a client that names another address with each
attempt is never slowed down when it guesses passwords.

## What Changes

- The Worker has two entrances. What arrives at its address is counted by
  `cf-connecting-ip`, which Cloudflare sets. The web app uses a named entrypoint
  that only a binding can reach, and is believed as before.
- `CLIENT_IP_HEADER` is no longer in `wrangler.jsonc`, and changes nothing on
  Workers. In a container it works as before.
- The READMEs, `wrangler.jsonc` and the Compose file say which address counts
  where, in a project without a web app too.

## Capabilities

### Modified Capabilities

- `typescript-deployment`: which address of a client counts on Workers.

## Impact

`src/worker.ts` and `wrangler.jsonc` of the TypeScript service, and the binding
of the web app. Deploy the service before the web app, as its README says: the
new binding names an entrypoint that an older version of the service does not
have. A web app that is still bound without the entrypoint passes on
`cf-connecting-ip`, so its clients are counted by that.
