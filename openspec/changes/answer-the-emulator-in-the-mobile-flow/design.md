## What was observed

With the pinned packages, `expo start --localhost` listened on 127.0.0.1 and
answered status and websocket requests that named it `localhost`. It answered
403 to the same requests naming it `10.0.2.2:8081`. Observed on Windows; the
failed run on Linux recorded the same 403 in the log of the device.

## The trade-off

`EXPO_PACKAGER_PROXY_URL` switches that check off while the server runs: a
request naming a foreign host was accepted too. No narrower setting of the
server was found. It is therefore set on the one step of a workflow that needs
it, on a runner that is thrown away, where the server still listens on this
computer only. It is not in the `start` script.

It also moves every address the server hands out to `10.0.2.2`, which only the
emulator of Android knows. The README says to use it for that emulator only.

Rejected:

- Starting without `--localhost`: accepts any host as well, and listens on
  every interface.
- `REACT_NATIVE_PACKAGER_HOSTNAME`: switches the check off as well.
- Rewriting the host in `metro.config.js`: the request is refused before it.

Not tried: forwarding the port with `adb reverse` and pointing the app at
`localhost`, which would keep the check on. It needs an emulator to prove.

## The wait

The step asks for the status as the emulator does. Metro answering `localhost`
would not show the fault. A 403 and an ended server fail at once; anything else
is asked again for 120 seconds. The time of the first bundle is not part of it:
the flow already waits 240 seconds for the first screen.

## Where the web app listens

Seen on the runner: Vite listened on `[::1]:3000` only, and `127.0.0.1` and the
emulator were refused. With the order of addresses set, it listens on
`127.0.0.1:3000` only, and the emulator was answered. Both are this computer
only. `--host` in the `dev` script was rejected: it changes the normal start of
every project.

## The page after a sign-in

The service answers a sign-in that names a page with a redirect to it, and the
client for Expo opens a browser for a redirect. The log of the device showed that
browser over the app. The page is now named on a sign-up only.

A sign-in of an address that is not confirmed sends the confirmation link again.
That link now leads to the start of the web app instead of its sign-in page.
When it no longer works, the service adds `error` to that address, and the start
used to drop it on the way to the sign-in. The start now takes that one value
along to `/sign-in`, which shows it. It takes no place to go from the address.

## Seen and left as it is

On a device `Response.json` is not a function, so the app says "That did not
work" where it means "The service does not answer". The flow does not need it.
