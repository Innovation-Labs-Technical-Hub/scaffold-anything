## Set up

The mobile app brings `@parcel/watcher`, whose postinstall `bun install` blocks.
That is expected.

## Develop

The mobile app talks to the API through the web app, so both have to run. In a
second terminal:

```sh
bun run --cwd apps/mobile start   # then `a` for Android, `i` for iOS
```

## Where things are

| Path | Holds |
| --- | --- |
| `apps/mobile/` | The app for Android and iOS. Its [README](apps/mobile/README.md) explains the layout, how to run it on a phone, the sign-in, and how to build it for others |
