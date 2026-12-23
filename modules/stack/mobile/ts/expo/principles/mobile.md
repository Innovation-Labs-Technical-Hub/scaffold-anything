# Mobile

## A feature has layers, and they point inwards

**Rule.** In `apps/mobile/src/features/<name>/`, `domain/` imports only itself
and the contract of the service. `application/` adds the use cases, as queries
and mutations, and names what it needs from outside as a port. `ui/` shows them.
`adapters/` stand behind a port, and only `src/composition.ts` knows them.

**Why.** Rules that know no screen, no storage and no network can be read and
tested without a phone. And what a library does can be replaced in one place.

**Checked by.** `bun run boundaries` (`app-domain-stands-alone`,
`app-application-knows-no-adapter`, `adapters-only-in-the-composition`).

## The app reaches the service in one way

**Rule.** Data comes through the client of the contract, which a feature is
given. A feature, a component and a screen send no request themselves. The app
imports nothing else of a service.

**Why.** The client is the one that is compared with the routes of the service.
And there is one place that decides what goes along with a request.

**Checked by.** `bun run lint` (`noRestrictedGlobals`, `noRestrictedImports`) and
`bun run boundaries` (`apps-use-contracts`).

## The session is in the secure store, and nowhere else

**Rule.** The session is kept with `expo-secure-store`: in the Keychain of iOS,
and encrypted with the Keystore of Android. It is never in a file, in
`AsyncStorage`, in a log, in an address or in the state of a screen. It is sent
to the address of the web app only, and in an app for others only over https.
A password is forgotten as soon as it was sent.

**Why.** Whoever has the session is the user. Files of an app end up in backups,
and any app can claim an address like `scaffold-sample://`.

**Checked by.** `bun run boundaries` (`session-behind-a-port`), and
`src/composition.test.ts`, `src/platform/api-origin.test.ts` and
`src/lib/query-client.test.ts` of the app.

## The service decides

**Rule.** The app hides what a user cannot use, and relies on nothing of it.
Rights, rules and limits are checked by the service with every request.

**Why.** Whoever wants to can send any request without the app.

**Checked by.** The tests of the service.

## Everybody can use it

**Rule.** Every control has a name and a role for a screen reader, is large
enough for a finger, and text grows with the size the user has chosen. Screens
work in light and dark, upright and on the side.

**Why.** People do not choose how they use a phone, and what is missing here is
missing for somebody completely.

**Checked by.** The tests find things by their names, as a screen reader does.
Review.
