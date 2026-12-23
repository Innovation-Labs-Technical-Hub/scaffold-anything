## Why

A second attempt to break the generated project found that a sign-up with a
text PostgreSQL cannot hold tells whether an address has an account, and that
the contract could hand the network on to a module. It also found ordinary
code that the new checks refuse for no reason.

## What Changes

- A request to the accounts with a zero byte is refused before anything looks
  up the address, and the name of an account is stored as it was checked.
- What a module may not reach for, the contract and the kernel may not either.
- Expressions can be named and converted, values of JSON columns keep their own
  form, and a module may hold documents and snapshots.

## Capabilities

### Modified Capabilities

- `typescript-service`: answers that tell nothing about accounts.
- `typescript-workspace`: the lint also holds for the contract and the kernel,
  and refuses only files that can run.

## Impact

`ecosystem.ts`, `library.database`, the service.
