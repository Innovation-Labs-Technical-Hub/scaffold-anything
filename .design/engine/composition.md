# Composition

Composition turns resolved answers into an ordered list of modules, each with
its placement values, or refuses with every reason at once.

## Steps

1. **Select.** Every chosen option names its modules. Modules of kind `base`
   are always selected, except one that says `only_without = "stack"` when the
   project has an app or service. An option chosen for a service places its
   modules once for that service.
2. **Close over requirements.** Required modules are added until nothing new
   appears. A module may only require one that is composed before it.
3. **Check conflicts.** A pair of selected modules where one refuses the other
   is an error that names both.
4. **Order.** By kind (`base`, `license`, `ecosystem`, `platform`, `library`,
   `stack`, `feature`, `provider`, `infrastructure`), then by id, then by
   service. The order decides the order of keys and sections in merged files,
   so it is part of the output.
5. **Render and merge.** Files are placed with the user's identity, and every
   contribution to a shared file is merged in memory. Two modules that write
   one file, or set one value differently, are an error that names both.
6. **Add what only the whole project knows:** the lock file that fits, or the
   README part that says how to make one; the decision record of the answers;
   the copies of the agent files; `.scaffold/answers.toml`.

The result is a tree in memory. Composing takes milliseconds, so `cargo xtask
matrix` does it for every combination the questions allow.

## Same language, different services

Several services of one language share libraries in `libs/core/*` and
`libs/utils/*`, and one workspace root (`go.work`, a Cargo workspace, one
`package.json` workspace list). A stack module placed twice
(`services/api`, `services/worker`) is two placements of one module, each
with its own values; their contributions to the workspace root merge as list
unions.

## Errors

An untested set of answers is refused before composition, by the questions:
"the option is not tested with the other answers", with what can be chosen
instead. An error of composition itself is a defect of the templates. It names
the modules, and the checks find it before a user can.
