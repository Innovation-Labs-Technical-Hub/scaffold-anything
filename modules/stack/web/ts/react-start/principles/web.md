# Web

## The app knows the service by its contract

**Rule.** The app imports the contract package of a service and nothing else of
it. It never reaches the database. Every answer is checked against a schema of
the contract. A request is sent by `src/lib/request.ts` and `api.ts` only, and nothing is kept
in a store of the browser, which every script of the page can read.

**Why.** Code that runs in a browser is public. And a service that can be
changed without looking into the app needs one agreed place between them.

**Checked by.** `bun run boundaries` (`apps-use-contracts`,
`database-only-through-the-door`) and `bun run lint` (`noRestrictedGlobals`).

## Features stay apart

**Rule.** Code is grouped by subject in `src/features/<name>/`. A feature does
not import another one, or a page. `src/components/` and `src/lib/` know no
feature.

**Why.** A page is the place where features meet. What only pages depend on can
be changed or removed without reading the rest.

**Checked by.** `bun run boundaries` (`features-stay-apart`,
`feature-public-entry`, `shared-code-knows-no-feature`).

## The server decides

**Rule.** The app hides what a user cannot use, and relies on nothing of it.
Rights, rules and limits are checked by the service with every request.

**Why.** Whoever wants to can send any request without the app.

**Checked by.** The tests of the service.

## Everybody can use it

**Rule.** Every page works with the keyboard alone, with a screen reader, on a
phone, and in light and dark. A mistake is explained in words at its field.

**Why.** People do not choose how they use a page, and what is missing here is
missing for somebody completely.

**Checked by.** The browser tests find things by their names, as a screen
reader does. The accessibility panel of
`bun run --cwd apps/web stories`. Review.
