# Licensing

Decision record: [0015](decisions/0015-licensing.md).

## This repository

- MIT, "Copyright (c) 2026 Innovation Labs Technical Hub", in
  [`LICENSE`](../LICENSE).
- Everything taken from elsewhere is listed in
  [`THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md) with its source,
  license and the paths it covers. Material without a license that allows
  reuse is not taken (principle in
  [`.principles/security.md`](../.principles/security.md)).
- Rust dependencies are limited by `deny.toml` to licenses on its allow list;
  `cargo xtask check` fails otherwise.

## Generated projects

- **The user owns the generated project.** The tool claims no copyright in
  it and adds no license terms of its own. Module sources are written so that
  they may be used, changed and relicensed by the user without conditions
  beyond MIT's, and the generated code carries no reference to this tool
  (decision 9: generated projects never depend on the tool).
- The user chooses the project's license in the first question (default MIT,
  *example* alternatives: Apache-2.0, proprietary with "All rights
  reserved"). The engine writes `LICENSE` from that answer, with the
  copyright holder and year stored in the answers file, so the bytes do not
  change between runs.
- **Notices travel with reused parts.** When a selected module contains files
  derived from third-party work (next-forge, for example; see
  [baas-template.md](baas-template.md)), the engine collects each module's
  `THIRD_PARTY.md` into the generated project's `THIRD_PARTY_NOTICES.md`. A
  project whose modules took nothing from elsewhere still gets the file,
  stating that.
- Dependencies are not notices: the generated project names its libraries in
  its manifests and lock files, under their own licenses. The catalog records
  each library's license ([stack-catalog.md](stack-catalog.md)) and the CI
  matrix runs a license check on every tested combination (*example*:
  `cargo deny` for Rust, a license checker per package manager), with an
  allow list of permissive licenses plus MPL-2.0 and EPL-2.0. A font inside a
  package may be under OFL-1.1; the built app serves it, so its module brings
  the notice. Copyleft
  services that run as separate, unmodified containers (Grafana, Loki under
  AGPL-3.0) are allowed and named in the generated README.

## Not yet decided

- Whether a proprietary project choice should also switch off modules whose
  default dependencies are copyleft (none in the current defaults link into
  the user's code).
