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
  cover together with the answers already given. If filtering leaves one
  option, the question is skipped and the choice shown in the review.
- **No dead ends.** Because lists are filtered by the answers above, every
  path through the tree ends in a tested combination.
- **Questions belong to modules.** A module's own questions (migrations tool,
  UI kit) are asked only when the module is selected. The tree above is the
  order; the questions themselves are declared in manifests.
- **The same tree drives `--default` and `scaffold.toml`.** A file answer is
  validated against the same filtered lists, so it cannot select what the
  terminal would not offer.
