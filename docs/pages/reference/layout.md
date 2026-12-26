---
title: Project layout
description: Where things are in a generated project.
---

This is the project that
[`scaffold new shop --default`](/scaffold-anything/start/first-project/) writes.
Parts for platforms you did not choose are absent.

| Path | Holds |
| --- | --- |
| `apps/web/` | The web app. Its `README.md` explains the layout, the sign-in and how to remove the sample pages |
| `services/api/` | The back end. Its `README.md` explains the layers, the settings and how to remove the sample modules |
| `libs/core/` | Code shared by several parts, by ecosystem: `libs/core/ts/` for TypeScript |
| `libs/utils/` | Shared technical helpers, by ecosystem |
| `contracts/` | Agreements between parts, such as API descriptions |
| `infra/docker/` | How it runs in containers. `compose.yaml` at the root includes the files of `infra/docker/compose/` |
| `infra/terraform/` | One directory per deployment target, for Terraform. A new project holds only its `README.md` here |
| `tools/` | The checks of the repository itself, with their own lock file |
| `.principles/` | The rules of the project and what checks each one |
| `.design/` | How it is built, and the decisions behind it |
| `openspec/` | What it does, as specs, and proposed changes |
| `.agents/skills/` | Skills for coding agents |
| `.claude/skills/` | A generated copy of them for Claude Code |
| `.scaffold/` | The answers the project was generated from. The project does not need it. Do not change the answers in it: `scaffold new` then refuses the project (not released yet) |
| `.github/workflows/` | Every check, and one for the web app in a browser |
| `AGENTS.md`, `CLAUDE.md` | Instructions for coding agents |
| `mise.toml` | The tool versions and the common commands |

Each app and service has its own `README.md`, `AGENTS.md` and `CLAUDE.md`.
What runs on a server has a `Dockerfile`, and in TypeScript a `wrangler.jsonc`
for Cloudflare Workers.

`docker compose up` starts what development needs, such as the database. The
profile `app` adds the images of the project itself.
