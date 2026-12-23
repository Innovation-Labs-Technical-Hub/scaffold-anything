# Contributing

Read [`AGENTS.md`](AGENTS.md) first: it is the short guide for people and
coding agents alike. The full rules are in [`.principles/`](.principles/README.md).

## Tools

| Tool | Version | How |
| --- | --- | --- |
| Rust | from `rust-toolchain.toml` | `rustup` installs it on first use |
| cargo-deny | 0.22.3 | `cargo install --locked cargo-deny@0.22.3`, or the release archive from its GitHub releases page, verified against the published SHA-256 |
| Node.js | 24 | needed only for the OpenSpec CLI |
| OpenSpec CLI | from `package-lock.json` | `npm ci` at the root |

The spikes under `spikes/` need their own toolchains (Go, Java, Python with
`uv`, Node.js); each spike's README says which.

## Checks

```sh
cargo xtask check
```

runs, in order: repository hygiene, formatting, clippy (warnings are errors),
tests, `cargo deny`, the agent-files check and strict OpenSpec validation. CI
runs the same command. Each step can run alone, for example
`cargo xtask clippy`.

## Changes

1. Behavior starts as an OpenSpec change under `openspec/changes/`.
2. Tests come before the code that makes them pass.
3. One logical change per commit, in conventional commit format.
4. A new Rust dependency needs a reason in its commit message and must pass
   `cargo deny`.
5. Third-party material is listed in
   [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) with its source and
   license.

## License

By contributing you agree that your contribution is licensed under the
[MIT License](LICENSE) of this repository.
