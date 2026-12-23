## Why

Somebody who had not written the apps tried to break them. A website that got
into the window of the desktop app could archive a project and sign the user
out, because the shell added the session to every request. The rules that keep
an app on its one way to the service had ways around them, and the rules for Go
saw only the files of the system they ran on. A sign-out that failed said
nothing.

## What Changes

- The shell takes a request only from the pages of the app, and what the
  service answers can not become a page that does something.
- The lint refuses the ways around the client that a feature, a screen or
  shared code of an app had.
- The rules for Go see every file of the shell, for each system it is made
  for, and refuse files and the store of the system reached another way.
- A sign-out that does not work says so.
- A password is forgotten as soon as it was sent.

## Capabilities

### Modified Capabilities

- `wails-desktop`: who may send a request through the shell, and which files
  its rules see.
- `typescript-mobile`: more ways around the client are refused, and what stays
  in memory after signing in.
- `typescript-web`: the same ways, and a sign-out that fails.

## Impact

`ecosystem.ts`, `ecosystem.go`, the desktop, mobile and web app, and the
contract of the service: a change without a body now sends an empty object. A
request of the desktop app that changes something has to be JSON.
