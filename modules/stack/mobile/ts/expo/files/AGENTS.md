# AGENTS.md

Instructions for work in this app, next to those of the whole repository.

- Read `README.md` for the layout and the commands, and `.principles/mobile.md`
  at the root for the rules.
- Expo changes with every SDK. Before you use a package of it, read its page for
  the version in `package.json`: `https://docs.expo.dev/versions/v58.0.0/`.
- Add a package of Expo or React Native with the version the SDK is made for;
  `bun run doctor` names it. A package with native code needs a new build of the
  app, and one that Expo Go does not have ends the use of Expo Go.
- Never edit `android/` and `ios/`. They are made from `app.json`, and Git
  ignores them.
- A feature gets what it needs from its context (`ui/<name>.ts`), and
  `src/composition.ts` puts it there. A feature exports what the screens use from
  its `index.ts`, and imports no other feature.
- Text is shown with `src/components/styled-text.tsx`, forms are made with
  `src/components/form.tsx`, and the look comes from classes of Tailwind.
- This app has React and Tailwind in other versions than the web app. That is on
  purpose: `README.md` says why.
