# Scaffold Sample

One repository for every app, service and library of Scaffold Sample, with
its rules, design, specs and instructions for coding agents.

## Set up

With [mise](https://mise.jdx.dev), which installs the pinned tools:

```sh
mise trust
mise install
mise run setup
```

Without mise, install the tools `mise.toml` names under `[tools]`, in the
same versions. Every name in capitals under `[env]` there is a variable: set it in
each terminal you work in. Then run:

```sh
npm ci --prefix tools --ignore-scripts
```

## Develop

## Check

```sh
mise run check                  # every check
```

It checks the documents for agents and the specs first, and fails when the agent
files are out of step with their source, or a spec is not valid. Without mise,
`npm --prefix tools run check` does this part.

## Deploy

## Where things are

| Path | Holds |
| --- | --- |
| `libs/core/`, `libs/utils/` | Code shared by several parts, by ecosystem |
| `contracts/` | Agreements between parts, such as API descriptions |
| `infra/docker/`, `infra/terraform/` | How it runs, in development and in production |
| `.principles/` | The rules of this project and what checks each one |
| `.design/` | How it is built, and the decisions behind it |
| `openspec/` | What it does, as specs, and proposed changes |
| `.agents/skills/` | Skills for coding agents; `.claude/skills/` is a generated copy |
| `tools/` | The project's own checks |
| `.scaffold/` | The answers this project was generated from. The project does not need it |

## License

See [LICENSE](LICENSE). Parts made by others are listed in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
