# 0001. Modules with manifests, not one template per combination

- Status: Accepted (tech lead, decision 2)
- Date: 2026-12-23

## Context

The tool offers several languages, frameworks and platforms. A template per
combination multiplies with every option and duplicates shared files.

## Decision

Each choice is a module: a directory with a `module.toml` manifest, a real
project in `files/`, and fragments for shared files. The engine composes the
selected modules and merges shared files by their structure.

## Consequences

- Adding an option adds one module, not one template per combination.
- Shared files need a merger per format; formats without a safe merger are
  avoided by layout (Compose `include:`, one workflow per ecosystem).
- Interactions between modules must be tested: see 0002 and the CI matrix.

## See

[engine/module-manifest.md](../engine/module-manifest.md),
[engine/composition.md](../engine/composition.md),
[engine/merging.md](../engine/merging.md), 0017.
