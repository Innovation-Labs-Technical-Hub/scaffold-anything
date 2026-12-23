# Stack catalog

The stacks the tool is to offer, as approved by the owner on 2026-12-23.
This table is the **target**: an option enters the questions only once the CI
matrix tests it ([ci-matrix.md](ci-matrix.md)). Decision record:
[0012](decisions/0012-stack-catalog.md).

Reasons in square brackets are the owner's. GitHub star counts appear only
where they are the reason, with their date.

## Approved table

### TypeScript (back end; default runtime Bun)

| Id | Choice | Default | Also offered | Reason |
| --- | --- | --- | --- | --- |
| T1 | Framework | Hono | NestJS, Fastify | [Owner's choice. Runs on both Bun and Cloudflare Workers] |
| T2 | Database | PostgreSQL + Drizzle | Prisma, Kysely; Cloudflare D1 | [One database shared with the other languages] |
| T3 | Sign-in | Better Auth | Keycloak, an external service | |
| T4 | Validation, API | Zod + OpenAPI | tRPC | |
| T5 | Background jobs | Cloudflare Queues; BullMQ when self-hosted | Trigger.dev, Temporal | |
| T6 | Test, lint | Vitest + Biome | ESLint + Prettier | [dependency-cruiser blocks imports across layers] |

### Go

| Id | Choice | Default | Also offered | Reason |
| --- | --- | --- | --- | --- |
| G1 | Framework | Gin | Echo, Chi, Fiber | [Most GitHub stars among Go web frameworks: 89.8k on 2026-12-23] |
| G2 | Database | sqlc + pgx | GORM, ent | [Write SQL, generate typed code; fits DDD better because the domain is not tied to an ORM. GORM has more stars, 40.1k against sqlc's 18.6k on 2026-12-23] |
| G3 | Migrations | golang-migrate | goose | |
| G4 | Dependency wiring | By hand | uber-go/fx | [google/wire is no longer developed] |
| G5 | Jobs, events | asynq + Watermill | River, Temporal | |
| G6 | Lint, layer checks | golangci-lint + `internal` directories | | |

### Rust

| Id | Choice | Default | Also offered | Reason |
| --- | --- | --- | --- | --- |
| R1 | Framework | Axum | Actix Web, Loco | |
| R2 | Database | SQLx | SeaORM, Diesel | |
| R3 | API docs | utoipa | | |
| R4 | gRPC when needed | tonic | | |
| R5 | Test, layer checks | cargo-nextest; each module is a crate | | |

### Java

| Id | Choice | Default | Also offered | Reason |
| --- | --- | --- | --- | --- |
| J1 | Framework | Spring Boot 4 + Spring Modulith | Quarkus, Micronaut | [Modulith is made for modular monoliths and checks module boundaries itself] |
| J2 | Database | Spring Data JPA / Hibernate + Flyway | jOOQ | |
| J3 | Mapping | MapStruct | By hand | |
| J4 | Test, layer checks | JUnit + Testcontainers + ArchUnit | | |
| J5 | Build | Gradle | Maven | |

### Python

| Id | Choice | Default | Also offered | Reason |
| --- | --- | --- | --- | --- |
| P1 | Framework | FastAPI | Django + Django Ninja, Litestar | |
| P2 | Database | SQLAlchemy 2 + Alembic | SQLModel | [Keeps the domain separate from the tables] |
| P3 | Background jobs | Celery | Temporal | |
| P4 | Tools | uv + Ruff + ty | Pyright instead of ty | |
| P5 | Layer checks | import-linter | | [Few stars (1.3k on 2026-12-23) but does exactly this job] |

### Web

| Id | Choice | Default | Also offered | Reason |
| --- | --- | --- | --- | --- |
| W1 | Default | React + TanStack Start + Tailwind + Astryx | shadcn/ui instead of Astryx | [Owner's choice. Start reached 1.0 in October. Astryx is still beta (0.7); its version will be pinned] |
| W2 | Other React | Next.js | React Router | |
| W3 | Beyond React | Nuxt for Vue, Angular | SvelteKit, Astro for content sites | [After the default set] |
| W4 | Data, forms, state | TanStack Query + TanStack Form + Zustand | React Hook Form | |
| W5 | Structure where the framework sets none | Follows bulletproof-react | | [Split by feature] |
| W6 | Tests | Vitest + Playwright + Storybook | | |

### Mobile

The iOS app must be built on a Mac. On a Linux machine only the Android app
and the shared code can be checked.

| Id | Choice | Default | Also offered | Reason |
| --- | --- | --- | --- | --- |
| M1 | Default (React Native) | Expo + Expo Router | Bare React Native | |
| M2 | UI for Expo | NativeWind | Tamagui, Unistyles | [Reuses the Tailwind classes of the web app] |
| M3 | Flutter | Bloc + dio + go_router + Drift | Riverpod | [Bloc separates layers clearly and fits clean architecture] |
| M4 | Kotlin Multiplatform | Compose Multiplatform + Ktor + Koin + SQLDelight | Separate UIs: SwiftUI + Compose | |
| M5 | Native iOS | SwiftUI, following clean-architecture-swiftui | The Composable Architecture (TCA) | |
| M6 | Native Android | Jetpack Compose + Hilt + Room, following Now in Android | | [Google's own sample] |
| M7 | On-device tests | Maestro | Detox | [One tool for every kind of app] |

### Desktop

| Id | Choice | Default | Also offered | Reason |
| --- | --- | --- | --- | --- |
| D1 | Default | Go Wails 3 + the default web stack | | [Owner's choice. Version 3 is released as stable] |
| D2 | Other | Tauri | Electron | [Tauri fits when the back end is Rust] |

### Infrastructure

| Id | Choice | Default | Also offered | Reason |
| --- | --- | --- | --- | --- |
| H1 | Toolchain | Turborepo + Vite; mise at the root | Nx, moon | [Turbo covers only TypeScript. mise pins versions and gives one set of dev, test and build commands for every language] |
| H2 | Cloudflare deploy | Workers for TypeScript; Containers for Go, Rust, Java, Python | | [Containers are generally available since April and need the paid Workers plan] |
| H3 | Terraform | AWS, GCP; on-premise with k3s | On-premise with Docker Compose only | [Written so it also runs with OpenTofu] |
| H4 | Self-hosted sign-in | Keycloak | Zitadel (AGPL), authentik | [Works for all five languages, Apache license] |
| H5 | Observability | OpenTelemetry + Grafana, Loki, Prometheus | SigNoz | |
| H6 | Cache | Valkey | Redis | [The open fork of Redis, BSD license] |
| H7 | Object storage | SeaweedFS; Cloudflare R2 when deployed | RustFS (young) | [MinIO has stopped (repository frozen), so it is not used] |
| H8 | Email in development | Mailpit | | |

### Backend as a service

The "set the keys and it runs" branch. The reference projects are all built
on Next.js.

| Id | Choice | Default | Also offered | Reason |
| --- | --- | --- | --- | --- |
| B1 | Main reference | next-forge (MIT) | ixartz/SaaS-Boilerplate: multi-tenancy and permissions built in | [Already a Turborepo monorepo with one package per service, closest to the owner's idea] |
| B2 | Further reference | create-t3-turbo | nextjs/saas-starter: many stars but not updated for a year; Open SaaS: requires the Wasp framework | [Web, Expo and Supabase in one repository] |
| B3 | Database, storage | Supabase | Appwrite, Convex, Firebase | [PocketBase has stopped, so it is dropped] |
| B4 | Sign-in | Supabase Auth | Clerk, WorkOS | [One service and one set of keys fewer] |
| B5 | Payments | Stripe | Polar | |
| B6 | Email, analytics, errors | Resend + PostHog + Sentry | | |

## Verification

Each library was looked up on 2026-12-23 in its official registry (npm,
PyPI, crates.io, the Go module proxy, Maven Central, Google Maven, pub.dev)
and its source repository (license file, archive status, latest release or
commit). Versions are the latest stable release at that date; the catalog will
pin exact versions when a module is built, not from this table.

### Problems found (reported to the owner; nothing was swapped)

The findings that needed a decision are settled in
[decision 0021](decisions/0021-notes-on-the-stack-catalog.md).

| Entry | Finding | Suggestion |
| --- | --- | --- |
| B2 create-t3-turbo (default reference) | Last commit 2025-12-12, a year ago: the same staleness the table gives as the reason to drop nextjs/saas-starter (last commit 2025-12-11) | Use it as a structural reference only, or pick another active example of web + Expo + Supabase |
| M5 clean-architecture-swiftui (default reference) | Last commit 2025-07-14, last release 3.0 in 2024-12 | Keep as a reference for structure, but do not copy code that targets older Swift and iOS versions; check against current Swift concurrency |
| G4 uber-go/fx (alternative) | Last release v1.24.0 on 2025-05-13, last commit 2025-12-27 | Low risk as an alternative; watch |
| T2 Prisma (alternative) | npm's `latest` tag points to a release candidate (8.0.0-rc.46) on the check date | Pin the latest stable release, never the tag |
| H5 Grafana and Loki (default) | AGPL-3.0. Running them unmodified as separate containers is fine; modifying them and offering them over a network brings source obligations | State it in the generated project's notices |
| H3 Terraform | The Terraform CLI is BUSL-1.1 (OpenTofu is MPL-2.0) | Run the generated Terraform in CI with OpenTofu too, as the owner's note implies |
| J2 jOOQ (alternative) | The open-source edition (Apache-2.0) supports only open-source databases; commercial databases need a paid edition | Fine with PostgreSQL; say so in the option's description |
| G6 golangci-lint | GPL-3.0 | A development tool, not linked into generated code: no effect on users' projects |

Claims in the table that were confirmed: google/wire is archived (2025-08-22);
MinIO's repository is archived (last release 2025-10-15); PocketBase's
repository is archived (last release v0.40.6, 2026-10-23); TanStack Start 1.0
was declared stable on 2026-10-13 (first stable `@tanstack/react-start`
1.169); Wails v3 is stable (v3.1.0, 2026-11-01); Cloudflare Containers became
generally available on 2026-04-13 (Cloudflare changelog) on the paid Workers
plan; Astryx is published by Meta Open Source (`@astryxdesign/*`, repository
`meta/astryx`), MIT, version 0.7.33; Spring Boot's current major is 4.

### Libraries

| Id | Library | Latest stable (date) | License | Status |
| --- | --- | --- | --- | --- |
| T1 | Hono | 5.0.5 (2026-12-22) | MIT | active |
| T1 | NestJS | 12.7.6 (2026-12-22) | MIT | active |
| T1 | Fastify | 5.12.10 (2026-12-15) | MIT | active |
| T2 | Drizzle ORM | 0.45.4 (2026-12-12) | Apache-2.0 | active, pre-1.0 |
| T2 | Prisma | 7.x stable; `latest` tag on an 8.0 RC | Apache-2.0 | active |
| T2 | Kysely | 0.29.10 (2026-12-17) | MIT | active, pre-1.0 |
| T3 | Better Auth | 1.7.31 (2026-12-18) | MIT | active |
| T4 | Zod | 4.6.7 (2026-12-12) | MIT | active |
| T4 | @hono/zod-openapi | 1.6.5 (2026-12-21) | MIT | active |
| T4 | tRPC | 11.37.2 (2026-12-18) | MIT | active |
| T5 | BullMQ | 6.9.0 (2026-12-19) | MIT | active |
| T5 | Trigger.dev SDK | 4.9.10 (2026-12-18) | MIT (SDK) | active |
| T5 | Temporal TypeScript SDK | 1.28.0 (2026-12-09) | MIT | active |
| T6 | Vitest | 5.1.2 (2026-12-16) | MIT | active |
| T6 | Biome | 2.6.12 (2026-12-22) | MIT OR Apache-2.0 | active |
| T6 | dependency-cruiser | 18.9.1 (2026-12-08) | MIT | active |
| T6 | ESLint | 10.17.0 (2026-12-11) | MIT | active |
| T6 | Prettier | 3.10.3 (2026-12-14) | MIT | active |
| G1 | Gin | v1.12.0 (2026-02-28) | MIT | active (commits 2026-12) |
| G1 | Echo | v5.5.0 (2026-12-12); v4 maintained | MIT | active |
| G1 | Chi | v5.5.0 (2026-10-14) | MIT | active |
| G1 | Fiber | v3.8.0 (2026-12-14); v2 maintained | MIT | active |
| G2 | sqlc | v1.31.1 (2026-04-22) | MIT | active (commits 2026-12) |
| G2 | pgx | v5.13.0 (2026-11-11) | MIT | active |
| G2 | GORM | v1.31.2 (2026-06-22) | MIT | active |
| G2 | ent | v0.14.6 (2026-03-17) | Apache-2.0 | active, pre-1.0 |
| G3 | golang-migrate | v4.20.1 (2026-09-09) | MIT | active |
| G3 | goose | v3.30.2 (2026-11-25) | MIT | active |
| G4 | google/wire | v0.7.0 (2025-08-22) | Apache-2.0 | archived |
| G4 | uber-go/fx | v1.24.0 (2025-05-13) | MIT | slow, see problems |
| G5 | asynq | v0.26.0 (2026-02-03) | MIT | active, pre-1.0 |
| G5 | Watermill | v1.5.3 (2026-08-25) | MIT | active |
| G5 | River | v0.51.3 (2026-12-18) | MPL-2.0 | active, pre-1.0 |
| G5 | Temporal Go SDK | v1.53.0 (2026-12-08) | MIT | active |
| G6 | golangci-lint | v2.16.0 (2026-12-09) | GPL-3.0 | active |
| R1 | Axum | 0.8.9 (2026-04-14) | MIT | active, pre-1.0 |
| R1 | Actix Web | 4.24.2 (2026-12-18) | MIT OR Apache-2.0 | active |
| R1 | Loco | 1.4.0 (2026-11-30) | Apache-2.0 | active |
| R2 | SQLx | 0.9.1 (2026-11-18) | MIT OR Apache-2.0 | active, pre-1.0 |
| R2 | SeaORM | 2.0.4 (2026-09-27) | MIT OR Apache-2.0 | active |
| R2 | Diesel | 2.4.1 (2026-12-04) | MIT OR Apache-2.0 | active |
| R3 | utoipa | 6.0.0 (2026-09-22) | MIT OR Apache-2.0 | active |
| R4 | tonic | 0.14.11 (2026-12-16) | MIT | active, pre-1.0 |
| R5 | cargo-nextest | 0.9.154 (2026-12-14) | Apache-2.0 OR MIT | active |
| J1 | Spring Boot | 4.2.1 (2026-12-17) | Apache-2.0 | active |
| J1 | Spring Modulith | 2.2.0 (2026-11-19) | Apache-2.0 | active |
| J1 | Quarkus | 4.0.2 (2026-12-15) | Apache-2.0 | active |
| J1 | Micronaut | 5.3.3 (2026-12-21) | Apache-2.0 | active |
| J2 | Spring Data JPA | 4.2.1 (2026-12-17) | Apache-2.0 | active |
| J2 | Hibernate ORM | 7.4.18 (2026-12-11) | Apache-2.0 | active |
| J2 | Flyway | 13.15.0 (2026-12-16) | Apache-2.0 (community) | active |
| J2 | jOOQ | 3.21.10 (2026-11-17) | Apache-2.0 for open-source databases | active |
| J3 | MapStruct | 1.6.3 (2026-12-18); 1.7 in RC | Apache-2.0 | active |
| J4 | JUnit | 6.1.3 (2026-11-27) | EPL-2.0 | active |
| J4 | Testcontainers for Java | 2.0.5 (2026-04-20) | MIT | active (commits 2026-12) |
| J4 | ArchUnit | 1.5.1 (2026-09-25) | Apache-2.0 | active |
| J5 | Gradle | 9.x (milestones of 9.10 in 2026-12) | Apache-2.0 | active |
| J5 | Maven | 3.10.3 (2026-12-10) | Apache-2.0 | active |
| P1 | FastAPI | 0.168.4 (2026-12-21) | MIT | active, pre-1.0 |
| P1 | Django | 6.1.4 (2026-12-02) | BSD-3-Clause | active |
| P1 | Django Ninja | 1.8.0 (2026-11-08) | MIT | active |
| P1 | Litestar | 2.25.0 (2026-10-18) | MIT | active |
| P2 | SQLAlchemy | 2.1.10 (2026-12-04) | MIT | active |
| P2 | Alembic | 1.20.1 (2026-10-22) | MIT | active |
| P2 | SQLModel | 0.0.51 (2026-12-16) | MIT | active, pre-1.0 |
| P3 | Celery | 5.7.0 (2026-11-05) | BSD-3-Clause | active |
| P3 | Temporal Python SDK | 1.38.0 (2026-12-09) | MIT | active |
| P4 | uv | 0.14.0 (2026-12-17) | MIT OR Apache-2.0 | active, pre-1.0 |
| P4 | Ruff | 0.17.8 (2026-12-17) | MIT | active, pre-1.0 |
| P4 | ty | 1.5.0 (2026-12-17) | MIT | active |
| P4 | Pyright | 1.1.414 (2026-09-10) | MIT | active |
| P5 | import-linter | 2.18 (2026-12-17) | BSD-2-Clause | active |
| W1 | React | 19.3.1 (2026-12-22) | MIT | active |
| W1 | TanStack Start | 1.170.1 (2026-12-05) | MIT | active |
| W1 | Tailwind CSS | 4.3.5 (2026-12-09) | MIT | active |
| W1 | Astryx (`@astryxdesign/core`) | 0.7.33 (2026-12-23) | MIT | beta |
| W1 | shadcn/ui (CLI `shadcn`) | 4.24.1 (2026-12-04) | MIT | active |
| W2 | Next.js | 16.5.3 (2026-12-22) | MIT | active |
| W2 | React Router | 8.5.5 (2026-12-16) | MIT | active |
| W3 | Nuxt | 4.7.1 (2026-12-17) | MIT | active |
| W3 | Angular | 22.3.4 (2026-12-17) | MIT | active |
| W3 | SvelteKit | 3.7.0 (2026-12-22) | MIT | active |
| W3 | Astro | 7.5.3 (2026-12-21) | MIT | active |
| W4 | TanStack Query | 5.108.9 (2026-12-18) | MIT | active |
| W4 | TanStack Form | 1.33.6 (2026-12-13) | MIT | active |
| W4 | Zustand | 5.1.1 (2026-12-22) | MIT | active |
| W4 | React Hook Form | 7.94.0 (2026-12-19) | MIT | active |
| W5 | bulletproof-react | no releases (last commit 2026-05-14) | MIT | reference project |
| W6 | Playwright | 1.66.1 (2026-12-22) | Apache-2.0 | active |
| W6 | Storybook | 11.1.0 (2026-12-22) | MIT | active |
| M1 | Expo | SDK 58 (58.1.5, 2026-12-22) | MIT | active; pinned at 58.1.4, because a release waits three days. SDK 59 is out for testing only |
| M1 | Expo Router | 58.1.2 (2026-12-22) | MIT | active |
| M1 | React Native | 0.89.1 (2026-12-22) | MIT | active; SDK 58 is made for 0.88.2 |
| M2 | NativeWind | 4.2.7 (2026-12-15) | MIT | active; needs Tailwind 3 ([0028](decisions/0028-mobile-app-with-expo.md)) |
| M2 | Tamagui | 3.3.3 (2026-11-17) | MIT | active |
| M2 | Unistyles | 3.9.1 (2026-12-08) | MIT | active |
| M3 | flutter_bloc | 9.1.4 (2026-12-16) | MIT | active |
| M3 | dio | 5.11.1 (2026-09-04) | MIT | active |
| M3 | go_router | 18.2.1 (2026-12-14) | BSD-3-Clause | active |
| M3 | Drift | 2.36.0 (2026-12-09) | MIT | active |
| M3 | Riverpod | 3.5.0 (2026-11-06) | MIT | active |
| M4 | Compose Multiplatform | 1.13.0 (2026-12-17) | Apache-2.0 | active |
| M4 | Ktor | 3.6.3 (2026-12-17) | Apache-2.0 | active |
| M4 | Koin | 4.2.2 (2026-11-04) | Apache-2.0 | active |
| M4 | SQLDelight | 2.4.1 (2026-10-06) | Apache-2.0 | active |
| M5 | clean-architecture-swiftui | 3.0 (2024-12); last commit 2025-07-14 | MIT | stale, see problems |
| M5 | The Composable Architecture | 1.27.1 (2026-12-21) | MIT | active |
| M6 | Jetpack Compose (BOM) | 2026.12.00 (2026-12-02) | Apache-2.0 | active |
| M6 | Hilt (Dagger) | 2.61 (2026-12-02) | Apache-2.0 | active |
| M6 | Room | 2.8.5 (2026-09-09) | Apache-2.0 | active |
| M6 | Now in Android | sample, last commit 2026-10-20 | Apache-2.0 | active |
| M7 | Maestro | v2.14.0 (2026-12-14) | Apache-2.0 | active |
| M7 | Detox | 20.51.4 (2026-10-28) | MIT | active |
| D1 | Wails | v3.1.0 (2026-11-01) | MIT | active ([0029](decisions/0029-desktop-app-with-wails.md)) |
| D1 | go-keyring | v0.2.9 (2026-12-12) | MIT | active; the store of the system on macOS, Linux and Windows |
| D2 | Tauri | 2.13.1 (2026-12-12) | Apache-2.0 OR MIT | active |
| D2 | Electron | 45.8.2 (2026-12-22) | MIT | active |
| H1 | Turborepo | 2.11.17 (2026-12-22) | MIT | active |
| H1 | Vite | 8.4.5 (2026-12-21) | MIT | active |
| H1 | mise | 2026.12.x (2026-12-21) | MIT | active |
| H1 | Nx | 24.1.1 (2026-12-22) | MIT | active |
| H1 | moon | 2.6.10 (2026-12-19) | MIT | active |
| H2 | Wrangler (Workers CLI) | 4.177.0 (2026-12-22) | MIT OR Apache-2.0 | active; the platform is a paid service |
| H3 | Terraform | v1.17.3 (2026-12-07) | BUSL-1.1 | active |
| H3 | OpenTofu | v1.13.13 (2026-12-22) | MPL-2.0 | active |
| H3 | k3s | v1.37.x; v1.38 in RC (2026-12) | Apache-2.0 | active |
| H4 | Keycloak | 26.8.4 (2026-12-21) | Apache-2.0 | active |
| H4 | Zitadel | v4.23.2 (2026-12-22) | AGPL-3.0 | active |
| H4 | authentik | 2026.11.1 (2026-12-17) | MIT (core) | active |
| H5 | OpenTelemetry Collector | v0.167.0 / v1.73.0 (2026-12-09) | Apache-2.0 | active |
| H5 | Grafana | 13.4.1 (2026-12-22) | AGPL-3.0 | active |
| H5 | Loki | 3.x stable; 4.0 in RC (2026-12-14) | AGPL-3.0 | active |
| H5 | Prometheus | 3.17.0 (2026-12-10) | Apache-2.0 | active |
| H5 | SigNoz | v0.157.0 (2026-12-22) | MIT (core) | active |
| H6 | Valkey | 9.2.2 (2026-12-09) | BSD-3-Clause | active |
| H6 | Redis | 8.12.2 (2026-12-08) | AGPL-3.0, RSALv2 or SSPL (choice) | active |
| H7 | SeaweedFS | 4.59 (2026-12-21) | Apache-2.0 | active |
| H7 | RustFS | 1.1.0 (2026-12-18) | Apache-2.0 | active, young |
| H7 | MinIO | last release 2025-10-15 | AGPL-3.0 | archived |
| H8 | Mailpit | v1.35.1 (2026-12-13) | MIT | active |
| B1 | next-forge | 6.0.3 (npm, 2026-05-28); last commit 2026-05-28 | MIT (license.md, "Copyright (c) 2025 Vercel") | active, slower |
| B1 | ixartz/SaaS-Boilerplate | v1.9.1 (2026-07-01) | MIT | active |
| B2 | create-t3-turbo | no releases; last commit 2025-12-12 | MIT | stale, see problems |
| B2 | nextjs/saas-starter | no releases; last commit 2025-12-11 | MIT | stale (as the table says) |
| B2 | Open SaaS | for Wasp 0.26 (2026-10-26) | MIT | active |
| B3 | Supabase | supabase-js 2.121.0 (2026-12-21) | Apache-2.0 (platform), MIT (client) | active |
| B3 | Appwrite | SDK 30.1.0 (2026-12-11) | BSD-3-Clause | active |
| B3 | Convex | SDK 1.52.0 (2026-12-17) | Apache-2.0 (client); backend FSL-1.1-Apache-2.0 | active |
| B3 | Firebase | JS SDK 13.5.1 (2026-12-14) | Apache-2.0 (SDK); service | active |
| B3 | PocketBase | v0.40.6 (2026-10-23) | MIT | archived |
| B4 | Clerk | `@clerk/nextjs` 7.15.3 (2026-12-18) | MIT (SDK); service | active |
| B4 | WorkOS | `@workos-inc/node` 12.6.0 (2026-12-14) | MIT (SDK); service | active |
| B5 | Stripe | `stripe` 23.4.0 (2026-12-17) | MIT (SDK); service | active |
| B5 | Polar | `@polar-sh/sdk` 1.9.0 (2026-12-18) | Apache-2.0 (platform), MIT (SDK) | active |
| B6 | Resend | `resend` 6.51.0 (2026-12-22) | MIT (SDK); service | active |
| B6 | PostHog | `posthog-js` 1.467.7 (2026-12-22) | MIT (core) | active |
| B6 | Sentry | `@sentry/nextjs` 11.29.0 (2026-12-21) | MIT (SDK); server FSL | active |

Services without a library of their own (PostgreSQL, Cloudflare D1, Queues,
R2, Workers, Containers, Supabase Auth, OpenAPI as a specification, SwiftUI)
were not looked up in a registry.
