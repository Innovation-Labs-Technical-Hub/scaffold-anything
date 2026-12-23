# AGENTS.md

Instructions for work in this app, next to those of the whole repository.

- Read `README.md` for the layout and the commands, and `.principles/web.md`
  at the root for the rules.
- Data comes from the API through `src/lib/request.ts`, with the calls of the
  contract. Declare queries and mutations in the feature they belong to, never
  in a component.
- A feature exports what the pages use from its `index.ts`. It imports no other
  feature; a page puts features together.
- Use the components of Astryx (`@astryxdesign/core/<Name>`) before writing
  one. Their props are in `node_modules/@astryxdesign/core/src/<Name>/<Name>.doc.mjs`.
  Tailwind is for the space between them.
- Forms are made with `src/components/form.tsx`, and every page works with the
  keyboard alone, on a phone, and in light and dark.
- Code that runs only on the server belongs in a file that imports
  `@tanstack/react-start/server-only`; the build fails when a browser would
  get it.
- `src/routeTree.gen.ts` is written by `bun run dev` and `bun run build`.
