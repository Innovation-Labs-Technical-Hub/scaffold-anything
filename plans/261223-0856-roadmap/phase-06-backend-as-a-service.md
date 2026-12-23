# Phase 06: Backend-as-a-service branch

Depends on: phase 02. Status: pending.

## Context

`.design/baas-template.md`: Next.js, modeled on next-forge (MIT, notice
recorded), defaults Supabase, Supabase Auth, Stripe, Resend, PostHog, Sentry.

## Requirements

- The copy gate (items 2 to 5) passes for every file derived from next-forge;
  the notice is added to this repository and to generated projects.
- Modules per provider concern with typed environment keys; the app refuses
  to start and names missing keys.
- Optional Expo client per the B2 reference.
- Provider calls tested against local emulators or in-memory adapters.

## Acceptance criteria (a person can check)

- `scaffold new` with the BaaS branch and default answers produces a project
  that, with the keys filled in from the providers' test modes, signs in,
  stores a record and takes a test payment.
- Without keys, the app prints the list of missing keys and exits.
- The generated `THIRD_PARTY_NOTICES.md` contains the next-forge notice.

## Risk and rollback

Risk: the B2 default reference is stale (see the report); decide before the
mobile client is built. Rollback: withdraw the branch.
