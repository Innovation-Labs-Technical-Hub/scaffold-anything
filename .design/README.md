# Design

How the tool is built and why. The rules it must satisfy are in
[`.principles/`](../.principles/README.md); the behavior users see is
specified in [`openspec/specs/`](../openspec/specs). This directory is the
bridge: it names structures, crates, formats and trade-offs.

Stack names that appear as examples are marked *example*. The stack itself
is decided in [stack-catalog.md](stack-catalog.md).

## Index

| Page | Holds |
| --- | --- |
| [engine/overview.md](engine/overview.md) | The engine end to end: crates, data flow, determinism |
| [engine/catalog.md](engine/catalog.md) | The catalog: questions, options, pinned versions, the tested matrix, the update command |
| [engine/module-manifest.md](engine/module-manifest.md) | What a module declares, with an example manifest |
| [engine/composition.md](engine/composition.md) | From answers to an ordered set of modules |
| [engine/merging.md](engine/merging.md) | Shared files merged by structure, per format |
| [engine/plan-and-apply.md](engine/plan-and-apply.md) | Plans, staged writes, updates that never overwrite a user's change |
| [engine/answers-file.md](engine/answers-file.md) | `scaffold.toml` in, `.scaffold/` state out |
| [question-flow.md](question-flow.md) | The questions as a tree, the backend-as-a-service branch included |
| [generated-layout.md](generated-layout.md) | The monorepo the tool writes, with one example per case |
| [ports-schema.md](ports-schema.md) | Provider-agnostic integrations: the neutral port schema |
| [tenancy.md](tenancy.md) | The multi-tenancy choice and what each option generates |
| [boundary-enforcement.md](boundary-enforcement.md) | The tool per language that fails a build on a crossed boundary |
| [agent-files.md](agent-files.md) | Instructions and skills for four coding agents, from one source |
| [ci-matrix.md](ci-matrix.md) | Which combinations CI proves, and how that stays affordable |
| [distribution.md](distribution.md) | How the binary reaches users |
| [stack-catalog.md](stack-catalog.md) | The approved stacks, defaults and alternatives, verified |
| [default-typescript-template.md](default-typescript-template.md) | What the default TypeScript template takes from its source repository |
| [baas-template.md](baas-template.md) | The backend-as-a-service branch, modeled on next-forge |
| [licensing.md](licensing.md) | License of this repository and terms of generated projects |
| [decisions/README.md](decisions/README.md) | Decision records |

## Evidence

Three spikes back parts of this design with running code:
[structural merging](../spikes/structural-merge/README.md),
[template sources](../spikes/template-sources/README.md) and
[one port in five languages](../spikes/ports-email/README.md).
