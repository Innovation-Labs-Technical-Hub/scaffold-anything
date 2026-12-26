# Question flow

The questions are a tree. Each node is asked only when the answers above it
make it relevant, and each list shows only options in the tested matrix,
highest rank first, with the default marked. Every question can be answered
with "default", and every side can be taken whole with "default for this
side". Texts are message ids; English is the source, other languages follow
([cli-architecture.md](../.principles/cli-architecture.md)).

Option names below come from the [stack catalog](stack-catalog.md); which of
them are offered at a given version depends on the matrix.

```text
1. Project
   ├─ name                                   → slug, package scopes, identifiers
   ├─ directory                              (new or empty, see plan-and-apply)
   └─ license, copyright holder              (year fixed now, stored)

2. Backend as a service?                     asked early: it changes everything below
   ├─ no  ─────────────────────────────────► 3
   └─ yes ─► BaaS branch
            ├─ provider: Supabase (default) | Appwrite | Convex | Firebase
            ├─ sign-in: provider's own (default) | Clerk | WorkOS
            ├─ payments: none | Stripe (default when asked) | Polar
            ├─ email, analytics, errors: Resend + PostHog + Sentry (default) | none
            ├─ clients: web (Next.js, fixed in this branch) [+ mobile Expo]
            ├─ custom services next to the BaaS? no (default) | yes ─► 4 for those services only
            └─ ► 6 (infrastructure: limited to the client deploy targets)

3. Platforms (multi-select)                  each answer fixes a directory
   ├─ back end   → services/<name>           (ask: how many services, their names; default "api")
   ├─ web        → apps/web
   ├─ desktop    → apps/desktop
   └─ mobile     → apps/mobile

4. Per platform, in the order chosen
   ├─ back end
   │   ├─ language: TypeScript | Go | Rust | Java | Python
   │   ├─ framework                          (per language)
   │   ├─ database access, migrations, jobs  (per language)
   │   ├─ integrations provider-agnostic?    yes (default) | no      → ports, see ports-schema
   │   └─ multi-tenant?                      no (default) | shared schema | schema per tenant
   ├─ web
   │   ├─ framework: React + TanStack Start (default) | Next.js | React Router | Nuxt | Angular | SvelteKit | Astro
   │   ├─ UI kit     (per framework: Astryx | shadcn/ui ...)
   │   └─ data, forms, state                 (per framework)
   ├─ desktop
   │   ├─ shell: Wails (default, reuses the web stack) | Tauri | Electron
   │   └─ UI: same as web (default) | own
   └─ mobile
       ├─ mode: hybrid (default) | native
       ├─ hybrid: React Native + Expo (default) | Flutter | Kotlin Multiplatform → apps/mobile
       └─ native: iOS (SwiftUI) → apps/mobile/ios, Android (Compose) → apps/mobile/android

5. Shared libraries                          not a question: derived (see generated-layout)

6. Infrastructure
   ├─ deploy target: Cloudflare (default) | containers only
   ├─ Terraform: none (default) | AWS | GCP | on-premise (k3s) | several
   └─ production services (multi-select):   observability, auth server, cache, object storage, dev mail

7. Agents and specs                          default: all four agents; OpenSpec and .design always on

8. Review
   └─ summary of answers → plan → apply
```

## Rules

- **Defaults first.** "Default" for the back end means Bun with Hono and the
  defaults of the TypeScript rows; for the web React, TanStack Start,
  Tailwind and Astryx; for mobile React Native with Expo; for desktop Wails
  with the web stack; toolchain Turborepo and Vite with mise at the root;
  deploy to Cloudflare. See [stack-catalog.md](stack-catalog.md).
- **The BaaS question comes before platforms** because it removes the
  back-end questions (the provider is the back end), fixes the web framework
  (the branch is built on Next.js, see [baas-template.md](baas-template.md))
  and reduces infrastructure to what the clients need.
- **Only tested options.** A list never shows an option the matrix does not
  cover together with the answers already given. A question without such an
  option is not asked and appears nowhere. Until a platform has a tested
  module, the tool says at the start what it can create today.
- **One option left.** The question is skipped when it takes exactly one
  answer, and the choice is shown in the review. A question that takes several
  answers, or none, is still asked: "none" is an answer too.
- **What an option needs.** An option of a list can need another one of the
  same list (`web` needs `backend`). Answering without it is refused with both
  names, and the terminal asks again.
- **Fixed names.** The names of the services are answered with `api` and not
  asked, until a project with several services is tested.
- **No dead ends.** Because lists are filtered by the answers above, every
  path through the tree ends in a tested set of options.
- **Questions belong to the catalog.** The order, the conditions and the
  defaults are data in `catalog/questions.toml`, so a stack adds its questions
  without code. The tree above is the target; a version asks the part of it
  that has tested options.
- **The same tree drives `--default` and `scaffold.toml`.** A file answer is
  validated against the same filtered lists, so it cannot select what the
  terminal would not offer.

## In the terminal

| Key | Does |
| --- | --- |
| Up, Down | Move; the reason of the option under the cursor is shown |
| Space | Marks an option where several can be chosen |
| Letters | In a list, move to the option that begins so; else type a text |
| Enter | Answers |
| Esc | One question back, with the earlier answer kept |
| Ctrl+C | Stops; nothing was written |

- The question is drawn in place, without taking over the screen, and becomes
  one line with its answer. Scrolling back shows the whole conversation.
- The cursor is a character (`>`), and a chosen option has a mark, so nothing
  depends on color. `NO_COLOR` turns colors off.
- Long lines wrap at the width of the terminal, long lists scroll, and a
  resize draws again.
- Without a terminal the command ends at once, with exit code 2 and the two
  ways that need none: `--default` and `--answers`.
- The terminal is given back to the shell as it was, also after Ctrl+C.
- An open question is watched from a second thread. When its terminal is gone, the
  library that reads the keys never returns; the watcher then ends the command,
  which is safe because nothing is written while a question is open. A terminal
  that goes away between two questions stops the command in the same way.
