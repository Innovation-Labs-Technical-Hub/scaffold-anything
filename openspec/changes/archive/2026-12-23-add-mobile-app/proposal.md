## Why

A product with a web app often needs an app for the phone, with the same
accounts and the same data. The questions have no answer for that yet.

## What Changes

- A new platform, mobile: an app for Android and iOS with Expo, Expo Router and
  NativeWind in `apps/mobile/`. It uses the client of the contract, signs in to
  the same service and shows the sample's projects and tasks.
- Its features have a domain, an application, adapters and screens, and the
  boundary check keeps them apart.
- The option is held back until the app was built for both systems and used in
  an emulator. Nobody is offered it before that.

## Capabilities

### New Capabilities

- `typescript-mobile`: what the generated mobile app does, where it keeps the
  session, and what its parts may use.

## Impact

A new module, new pins, two tested combinations with a lock file of their own.
The rules of the TypeScript workspace get borders for apps with layers, which
hold for the web app, too.
