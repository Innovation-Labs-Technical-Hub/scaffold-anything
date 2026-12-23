# Principles

These are the rules this repository is built under. They bind every
contributor, human or coding agent. Each rule has three parts:

- **Rule**: what must be true.
- **Why**: the reason, so the rule can be applied to cases it does not name.
- **Checked by**: what enforces it. A check marked *(planned)* does not exist
  yet; until it does, review enforces the rule and the roadmap names the phase
  that builds it.

A change that breaks a principle first changes the principle, in its own
reviewed commit that says why. A feature change never bypasses one.

These principles cover this repository: the `scaffold` command line tool, its
engine and its template modules. Every generated project receives its own
`.principles/`, assembled from the modules it was built from; the rules for
those live in [templates.md](templates.md).

Principles say what must hold. The design that satisfies them is in
[`.design/`](../.design/README.md). Observable behavior is specified in
[`openspec/specs/`](../openspec/specs).

## Index

| File | Topic |
| --- | --- |
| [product.md](product.md) | What the tool is for, what it promises, what it will not do |
| [cli-architecture.md](cli-architecture.md) | One engine, layered modules, structural merging, plan before apply |
| [templates.md](templates.md) | Template modules as real projects, tested combinations, generated baseline |
| [engineering.md](engineering.md) | Tests, determinism, module size, dependencies, commits |
| [security.md](security.md) | Supply chain, code that runs on a user's machine, secrets |
| [spec-first.md](spec-first.md) | OpenSpec workflow and decision records |
| [working-in-this-repo.md](working-in-this-repo.md) | How people and agents work here |

## The one check command

`cargo xtask check` runs every check that exists today, in the order CI runs
them. It is the gate before a commit lands. CI calls the same command and
nothing else, so a green laptop means a green CI.
