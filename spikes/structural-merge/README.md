# Spike: merging shared files by structure

Throwaway code. It answers one question for the engine design and is not
product code; the engine will reimplement what is kept here, with its own
tests.

**Question.** Can files that several modules contribute to be merged on
parsed structure, deterministically, keeping comments and key order where the
format has them, and refusing conflicting values?

**Setup.** Three modules (`base`, `web`, `api`; the stack names in the
fixtures are examples) each contribute to `package.json`, `Cargo.toml`,
`compose.yaml`, `AGENTS.md` and `.gitignore`. A fourth case merges only the
`include:` list of a root compose file. Rules for every format: the first layer
is the starting document; maps merge key by key and keep first-seen key order;
lists are unions in first-seen order; one scalar set to two values is a
conflict naming the path and both modules.

**Run.** `cargo test` in this directory (own workspace, not part of the
product build). `cargo run` prints the merged files.

## Result

| Format | Library | Comments kept | Order kept | Conflicts detected | Verdict |
| --- | --- | --- | --- | --- | --- |
| JSON (`package.json`) | `serde_json` with `preserve_order` | not in the format | yes | yes | Works |
| TOML (`Cargo.toml`, `pyproject.toml`) | `toml_edit` 0.25 | yes, including those of inserted tables and values | yes, after two fixes below | yes | Works |
| YAML (`compose.yaml`, workflows) | `yaml-edit` 0.3 (lossless tree) | only those of the first layer; a comment above an inserted entry is lost | yes | yes | Partly |
| YAML include list | same | yes, every module file stays whole | yes | n/a | Works |
| Markdown (`AGENTS.md`, `README.md`) | level-two headings, code fences respected | yes | yes | n/a (text is appended) | Works |
| Line lists (`.gitignore`) | blocks keyed by their comment | yes | yes | n/a | Works |

All ten tests pass: golden output per format, the same bytes on a second run,
and one conflict test each for JSON, TOML and YAML. The merged
`package.json` and `Cargo.toml` parse again, and `docker compose config`
accepts the merged `compose.yaml`.

Fixes the first run needed, which the engine must keep:

- `toml_edit` prints tables by their position in the source document, so a
  table from a later module landed between the tables of the first one. Each
  layer's table positions are offset so new tables follow all earlier ones.
- Values appended to a TOML array carry their own spacing; the array is
  re-formatted only when something was appended.
- Two Markdown lists that meet are joined without a blank line, otherwise the
  list turns "loose" and renders differently.
- Line-list blocks with the same comment are one block, otherwise
  `# Build output` appears twice.

## What this means for the design

1. Merge on structure for JSON, TOML, Markdown sections and line lists. These
   cover `package.json`, `Cargo.toml`, `pyproject.toml`, `go.work` (line
   based, same as line lists), `AGENTS.md`, `README.md` and ignore files.
2. Avoid merging YAML. Use each format's own composition instead: Compose
   `include:` (one file per module, the root file only lists them), one
   GitHub Actions workflow file per module or ecosystem, Kubernetes and
   Terraform as separate files per module. Where YAML must be merged, only
   lists and new keys without comments are allowed, and the manifest marks such
   fragments as comment-free.
3. Conflicts are cheap to detect and name both modules, so the composition
   check can run over every combination in the catalog without building
   anything.
4. Module order must be deterministic (requirements first, then module id),
   because order decides key order in the output.

Not tested here: three-way update merges against a user's edits (the design
uses recorded hashes instead), JSON with comments (`tsconfig.json` is JSONC:
it needs `jsonc-parser` or a rule that modules own `tsconfig` files whole),
and YAML anchors.

## Dependencies and licenses

`serde_json` (MIT or Apache-2.0), `toml_edit` (MIT or Apache-2.0),
`yaml-edit` (Apache-2.0).
