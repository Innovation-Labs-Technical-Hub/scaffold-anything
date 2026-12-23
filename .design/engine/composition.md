# Composition

Composition turns resolved answers into an ordered list of modules, each with
its placement values, or refuses with every reason at once.

## Steps

1. **Select.** Every chosen option names its modules. `base` is always
   selected. Each platform adds its `platform.*` module. Each app or service
   adds its stack module with its placement values (`service = "api"`).
   Features, providers and infrastructure add theirs.
2. **Close over requirements.** Required modules are added until nothing new
   appears. A required module that has questions of its own takes their
   answers or defaults.
3. **Check conflicts.** A pair of selected modules where one conflicts with the
   other is an error naming both and the options that brought them in.
4. **Derive ecosystems.** The set of ecosystems in the project (`npm`, `go`,
   `cargo`, `jvm`, `python`, `dart`, `swift`) decides the library layout (one
   level or two, see [generated-layout.md](../generated-layout.md)) and adds
   one `ecosystem.*` module per ecosystem: its workspace root file and its
   toolchain pins.
5. **Order.** Modules are ordered topologically by requirement, ties broken by
   kind (`base`, `ecosystem`, `platform`, `stack`, `feature`, `provider`,
   `infrastructure`) and then by id. The order decides the order of keys and
   sections in merged files, so it is part of the output.
6. **Dry merge.** Every contribution to every shared file is merged in memory.
   A conflict (two modules setting one value differently) is a composition
   error. This step is cheap enough to run on every combination of the
   catalog in a unit test, without building anything.

## Same language, different services

Several services of one language share libraries in `libs/core/*` and
`libs/utils/*`, and one workspace root (`go.work`, a Cargo workspace, one
`package.json` workspace list). A stack module placed twice
(`services/api`, `services/worker`) is two placements of one module, each
with its own values; their contributions to the workspace root merge as list
unions.

## Errors

Composition errors carry the option ids that caused them and a message id, so
the CLI can say: "Fiber (back end) and the tenancy feature cannot be combined
yet: no tested combination contains both." The second half is the common case:
an untested pair is reported as untested, not as impossible.
