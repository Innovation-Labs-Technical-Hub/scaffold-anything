# 0009. The tool is written in Rust

- Status: Accepted (task brief)
- Date: 2026-12-23

## Context

The tool must be one binary, start fast, run on Linux, macOS and Windows,
and must not depend on any of the ecosystems it generates.

## Decision

Rust, edition 2024, toolchain pinned in `rust-toolchain.toml`, with clippy
pedantic as errors and `cargo deny` for advisories, licenses and sources.
Repository tasks run through `cargo xtask`.

## Consequences

- No runtime for users to install.
- The rendering of port contracts is Rust code in this repository, used when
  modules are built, not in generated projects.
