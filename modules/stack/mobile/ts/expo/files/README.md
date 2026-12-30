# mobile

The app of Scaffold Sample for Android and iOS: React Native with Expo, Expo
Router and Tailwind classes through NativeWind. It signs in to the same service
as the web app and shows the same projects and tasks.

## Run

The app reaches the service through the web app, so start both first: `docker
compose up` for the database and the mail, and `mise run dev` at the root of the
repository. Without mise, set `APP_ORIGINS` to `scaffold-sample://` in the
terminal of `bun run dev`, or nobody can sign in here. The app starts without the
web app, and then says that the service does not answer. Here:

| Command | Does |
| --- | --- |
| `bun run start` | Starts the server that gives the code to the app. Then `a` opens the app in an emulator of Android, and `i` in the simulator of iOS, both in Expo Go |
| `bun run start:lan` | The same for a phone in the same network |
| `bun run android`, `bun run ios` | Builds the app itself instead of using Expo Go. Needs Android Studio or, on a Mac, Xcode |
| `bun run test` | The tests of the screens, the sign-in and the functions |
| `bun run build` | Makes the code for both systems, as in an app for others, into `dist/` |
| `bun run e2e` | Uses the app in an emulator or a simulator as a person does, with [Maestro](https://docs.maestro.dev/maestro-cli/how-to-install-maestro-cli) 2.14.0 |
| `bun run doctor` | Asks Expo whether the packages fit together. Needs the network |

**On a phone.** A phone does not know this computer as `localhost`, so the app
needs another address. Put it into a file `.env.local` next to `app.json`, which
Git ignores and Expo reads when it starts:

```dotenv
EXPO_PUBLIC_API_ORIGIN=http://localhost:3000
```

With a cable and Android, this address is right after
`adb reverse tcp:3000 tcp:3000`. Run `bun run start`.

Without a cable, put the address of this computer there, such as
`http://192.168.0.7:3000`, and let the network reach the web app. `mise run dev`
does not do that, so end it, and start both by themselves at the root of the
repository, each in its own terminal:

```sh
bun run --cwd services/sample-service dev
```

```sh
bun run --cwd apps/web dev --host
```

Then run `bun run start:lan` here. Everybody in that network can now reach the web
app and the service behind it. A link in a mail still names `localhost`: open it on
this computer.

Expo Go takes one version of the SDK: the emulator and the simulator get the
right one by themselves, and for a phone it is at <https://expo.dev/go>.

## Where things are

| Path | Holds |
| --- | --- |
| `src/app/` | The screens. The name of a file is the address of its screen, and `_layout.tsx` says who may see which |
| `src/features/<name>/domain/` | What the app decides by itself, without a screen, a network or a library |
| `src/features/<name>/application/` | The use cases, as queries and mutations, and the port: what the feature needs from outside |
| `src/features/<name>/adapters/` | What stands behind a port |
| `src/features/<name>/ui/` | The parts of the screens, and the context with what the feature was given |
| `src/composition.ts` | Puts the adapters together. The only file that knows all of them |
| `src/platform/` | The secure store, the address of the service, and how a request is sent |
| `src/components/`, `src/lib/` | What several features share |
| `assets/` | Pictures and fonts, once you have some: `require('../../assets/logo.png')` |
| `.maestro/` | What a person does with the app, for a device |

The features of projects and tasks have no adapter. Their port is the client
that comes with the contract of the service, and it is the same one the web app
uses.

## Try it as a person does

`.maestro/sign-in.yaml` signs up, follows the link in the mail, signs in, works,
starts the app again and signs out. It uses the app itself and not Expo Go:

1. Start what the app needs, as above, and an emulator or a simulator.
2. `bun run android` or `bun run ios` builds the app, opens it, and stays as the
   server that gives it its code.
3. `bun run e2e` in another terminal. Pictures and logs go to `dist/e2e/`.

If `bun run start` is the server instead, an emulator of Android is refused and
the app shows "Unable to load script": the emulator calls this computer
`10.0.2.2`, and the server answers 403 to that. Set `EXPO_PACKAGER_PROXY_URL`
to `http://10.0.2.2:8081` in the terminal of `bun run start`. Every address the
server then hands out names `10.0.2.2`, so use it for the emulator of Android
only.

This switches the server's check of the address off, not only for the emulator:
while it runs, it answers a request under any name, also from a web page that
points a name of its own at this computer. End the server when you are done.

An emulator of Android arrives on `127.0.0.1`. Where `localhost` is also `::1`,
as on Windows and many computers with Linux, the web app may listen there only,
and the app says "The service does not answer". Set `NODE_OPTIONS` to
`--dns-result-order=ipv4first` in the terminal of `mise run dev`.

`.github/workflows/mobile.yml` does this with an emulator of Android when the app
changed on `main`, and builds the app for iOS on a machine with macOS. Such a
machine costs more in a private repository.

## How sign-in works

The service keeps the accounts. After the sign-in the app keeps the session
cookie in the secure store of the phone, and sends it with each request to the
web app, which passes `/api/` on. The cookie is not in a backup. On iOS it can be
read only while the phone is unlocked; Android has no such setting.

- **The app names itself** as `scaffold-sample://` in the header `expo-origin`.
  The service takes a change from it because `APP_ORIGINS` in `mise.toml` has
  that name. This opens nothing to websites; the README of the service says why.
- **Links in mails open the web app.** Another app could claim the scheme of
  this one and get the link. The user confirms the address in the browser, comes
  back and signs in.
- **iOS keeps the Keychain** when an app is removed. Whoever installs it again on
  that phone is still signed in, until the session ends.

## Two versions of React and Tailwind

React Native brings a renderer that takes one exact version of React, and
NativeWind 4 is made for Tailwind 3. So both differ here from the web app. Each
app gets its own, because packages are installed apart. The class names are the
same in both, except for what is new in Tailwind 4.

## Build it for others

1. In `app.json`, put your own identifier in place of
   `com.example.scaffoldsampleapp`, twice, and once in `.maestro/sign-in.yaml`. It
   cannot change after the first release. Add an icon: Expo shows an empty one until then.
2. Set `APP_ORIGINS=scaffold-sample://` for the service where it runs.
3. Set `EXPO_PUBLIC_API_ORIGIN` to the address of the web app when you build.
   It has to be `https://`, or the app does not start. It becomes a part of the
   app, so it is no place for a secret. An address you set for a phone, as above,
   has to go first.
4. Build with `bun run android --variant release` or
   `bun run ios --configuration Release`. Both make the native project
   from `app.json` first. For a store the app is signed with your own key:
   <https://docs.expo.dev/guides/local-app-production/> has the steps.

Not here yet: updates without a store, push messages, and a record of crashes.

## Remove the sample

Remove the sample of the service first: its README says how.

1. Delete `src/features/projects/`, `src/features/tasks/` and `src/app/projects/`.
2. Write the first screen anew in `src/app/index.tsx`:

   ```tsx
   import { Screen } from '../components/screen.tsx';
   import { StyledText } from '../components/styled-text.tsx';

   export default function HomeScreen() {
     return (
       <Screen>
         <StyledText look="heading">Welcome</StyledText>
       </Screen>
     );
   }
   ```

3. In `src/app/_layout.tsx`, remove what names projects and tasks, and give the
   first screen its title. In `src/composition.ts`, remove the last statement
   with what only it uses.
4. In `src/lib/explain.ts`, remove the sentences about projects and tasks.
5. In `src/composition.test.ts` and `src/screens.test.tsx`, remove the tests
   about them, put `Welcome` where a test waits for `Garden`, and open `/` where
   one that stays opens `/projects/garden`. At the top of
   `src/screens.test.tsx`, remove the line `import './app/projects/[id].tsx';`
   as well: without its screen, the tests do not start.
6. In `.maestro/sign-in.yaml`, remove the steps from the name of the project to the
   picture, and put `Welcome` in place of `Your projects` and `Garden`.
7. Run `bun run check` at the root. It names what nobody uses any more.
