# Merging shared files

Some files belong to the project rather than to one module: workspace roots,
the dev compose file, CI, `AGENTS.md`, ignore files. Modules contribute
fragments; mergers combine them by structure. Evidence:
[structural merge spike](../../spikes/structural-merge/README.md).

## Rules for every format

- The first contribution, in module order, is the starting document; later
  ones merge into it.
- Maps merge key by key and keep the order in which keys first appeared.
- Lists are unions in first-seen order, unless the format's merger declares a
  list as a value (then it is a scalar for conflict purposes).
- One scalar set to two different values by two modules is a conflict naming
  the path and both modules. Nothing is written.
- Comments are kept wherever the format and its library allow.

## Formats

| Format id | Files | Library (Rust) | Notes |
| --- | --- | --- | --- |
| `json` | `package.json` | `serde_json` with `preserve_order` | No comments in the format |
| `toml` | `Cargo.toml`, `pyproject.toml`, `mise.toml` | `toml_edit` | Comments kept; table positions offset per layer; arrays re-formatted only when appended |
| `markdown-sections` | `AGENTS.md`, `README.md` | own, line based, fence aware | Level-two sections merge by heading; lists that meet stay one tight list, tables with the same columns become one table; a heading without text only gives a later section its place |
| `lines` | `.gitignore`, `.dockerignore` | own | Blocks keyed by their comment; each line once |
| `compose-include` | root `compose.yaml` | own, line based | Reads and writes only a name and the `include:` list; anything else is an error |

`go.work` and JSON with comments get a merger with the first module that needs
one. There is no merger for YAML in general, on purpose.

## Avoid merging where the format composes itself

The spike showed that YAML comments above inserted entries are lost. YAML is
also where most shared infrastructure lives. So the design avoids merging it:

- **Compose.** The root `compose.yaml` holds only an `include:` list. Each
  module ships `infra/docker/compose/<module>.yaml` whole.
- **CI.** One workflow file per ecosystem or app
  (`.github/workflows/ci-go.yml`), never one merged workflow.
- **Terraform.** One directory per module under `infra/terraform/`; HCL is
  not merged at all.
- **Kubernetes manifests** (if added later): one file per module, a
  kustomization list merged as lines.

## Updates

Mergers are deterministic, so the engine can recompute the merged file of the
previous version and of the new version. How that meets a user's edits is in
[plan-and-apply.md](plan-and-apply.md).
