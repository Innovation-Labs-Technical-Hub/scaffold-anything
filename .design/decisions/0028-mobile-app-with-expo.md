# 0028. The mobile app: layers in every feature, versions of its own

- Status: Accepted (tech lead)
- Date: 2026-12-23

## Context

The owner chose Expo with NativeWind for the mobile app, and asked for clean
architecture and DDD in it. Expo recommends a `src/` directory with the screens
in `src/app/` and says nothing about layers. The app stands next to a web app
that groups its code by feature, without layers.

React Native 0.88 brings a renderer for exactly React 19.3.0, and the web app
has 19.3.1, which was released together with new versions of older lines.
NativeWind 4 is made for Tailwind 3, and the web app has Tailwind 4.

## Decision

- **A feature has four layers.** `domain/` holds what the app decides by itself
  and imports the contract only. `application/` holds the use cases as queries and
  mutations, and the port. `adapters/` stand behind the port. `ui/` shows it.
- **TanStack Query belongs to the application.** A use case of a client is mostly
  what is asked for, kept and asked for again. Wrapped in something of our own,
  that would be a second, worse library.
- **The client of the contract is the port** of a feature that only talks to the
  service. An adapter that repeats it would add nothing. The sign-in has a real
  adapter, because the library behind it does more than the app needs.
- **One file puts the adapters together,** `src/composition.ts`, by hand, as in the
  service ([0020](0020-typescript-wiring-by-hand.md)). Features get theirs
  through a context of React.
- **Rules of the business stay in the service.** The limits of a name come from
  the contract. The domain of the app is small on purpose: what a mark looks like
  before the service has answered, or whether a project still takes changes.
- **React and Tailwind have a second version,** for this module only, with the
  reason in the catalog. The web app keeps its own.
- **No shared components** with the web app: the tech lead's decision, and nothing
  in the two has the same form.

## Consequences

- The class names of Tailwind are the same in both apps, the version is not.
  Somebody who knows only Tailwind 4 meets a missing one. NativeWind 5, which is
  made for Tailwind 4, is a release candidate; when it is stable, the app moves to
  it and the second version of Tailwind goes. The web app does not wait for that.
- The second version of React goes when the renderer in React Native takes the
  version the web app has. NativeWind has no part in that.
- The documentation of NativeWind 4.2.7 names Expo SDK 57 as the newest it
  supports. With SDK 58 the types, the tests and the code for both systems are
  proven here, and an app on a device is not.
- `expo-doctor` is a command of the project and no part of its check. It asks
  Expo over the network which patch is the newest, so it would fail on a day when
  nothing in the project changed. It also names packages that Bun has linked
  twice; the code for both systems holds each package once.
- One flow of Maestro uses the app on an emulator of Android, in development: a
  finished app takes `https://` only, and a runner has none. The finished app is
  built, and not opened.
- The rules for layers are written for any app that has such directories, so the
  next one gets them without a change.

## See

[boundary-enforcement.md](../boundary-enforcement.md),
[0027](0027-sign-in-outside-the-browser.md),
<https://docs.expo.dev/router/reference/src-directory/>.
