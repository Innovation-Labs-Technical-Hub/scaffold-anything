# Engine overview

The tool is one engine behind three ways in. Everything between "answers" and
"files on disk" is a pure function of the answers and the catalog embedded in
the binary.

```text
 terminal questions ─┐
 --default ──────────┼─► Answers ─► resolve ─► compose ─► render ─► merge ─► Plan ─► apply
 scaffold.toml ──────┘     │          │           │          │         │        │        │
                           │      catalog      modules    sources   mergers   shown   staged,
                           │      (embedded)   ordered    renamed   by format  to the  moved into
                           │                                                    user    place
                           └─────────────────────────────────────────────────────────► .scaffold/
                                                                                       answers + hashes
```

1. **Answers.** A typed value: project identity, platforms, the stack per
   platform, features, providers, infrastructure, agent files. All three
   entries produce it; nothing downstream knows which one did.
2. **Resolve.** Answers are checked against the catalog: every chosen option
   must exist, be offered for this platform, and be covered by the tested
   matrix. Defaults fill what the answers leave open.
3. **Compose.** Options map to modules. Requirements are added, conflicts are
   refused, and modules are put in a deterministic order. See
   [composition.md](composition.md).
4. **Render.** Each module's files are copied with the project identity applied
   through the module's rename table and the target directory applied from its
   placement rule. No placeholder syntax exists. See
   [module-manifest.md](module-manifest.md).
5. **Merge.** Contributions to shared files are merged by format-aware mergers.
   Conflicts stop generation before anything is written. See
   [merging.md](merging.md).
6. **Plan.** The desired tree is compared with the target directory: create,
   update, keep, conflict, remove. The plan is shown (or only printed with
   `--dry-run`). See [plan-and-apply.md](plan-and-apply.md).
7. **Apply.** The tree is written to a work directory and moved into place only
   when every file is written. The answers and the hashes of what was written
   go to `.scaffold/`.

## Crates

Each crate has one job and is small enough to read in one sitting.

| Crate (`crates/`) | Holds |
| --- | --- |
| `tree` | The file tree the engine builds; path rules that hold on every platform |
| `merge` | One merger per format for files several modules write |
| `manifest` | What a module is, and the rules it must keep |
| `catalog` | Questions, options, pinned versions, texts, tested combinations |
| `answers` | Answers files, and the rules for names |
| `questions` | Which question comes next, which options are tested with the answers so far |
| `render` | The sample identity rewritten to the user's, and the search for what is left of it |
| `agent-files` | Agent instruction and skill files from one source, with drift checks |
| `compose` | The engine: answers in, tree out |
| `plan` | Targets, plans, staged writes, recorded state |
| `sources` | The catalog and the modules, embedded or read from a directory |
| `prompt` | Questions in a terminal |
| `cli` | The `scaffold` command |
| `cli-fixtures` | The same command over the test modules in `fixtures/`; never shipped |
| `pty-session` | A pseudo-terminal for tests; never shipped |

`xtask` holds the repository tasks behind `cargo xtask`.

Dependencies point one way: `cli` uses `compose`, `plan` and `prompt`; those
three do not know each other, and `tree` and `merge` know nothing. `cargo xtask
boundaries` holds each crate to its list and refuses `std::process`, network
and clock use where they do not belong.

## Determinism

Same answers and same version give the same bytes. That rules out, inside the
engine:

- clocks: the copyright year in a generated `LICENSE` comes from the answers
  (filled once, at answer time, and stored in the answers file);
- environment: user name, locale, `HOME`, current directory names;
- unordered iteration: maps are `BTreeMap` or ordered vectors; directory
  walks are sorted;
- network and processes: nothing is fetched or run.

File modes are part of the output (an executable `gradlew` or `mvnw` stays
executable). Line endings are written as LF on every platform; a
`.gitattributes` in the base module tells Git so.

## Embedding

The build script of `sources` embeds every file of `catalog/` and `modules/`
in the binary. The binary is therefore the whole versioned product: no
download at generation time, and `.scaffold/answers.toml` records the version
and a hash over all embedded files. The files are not compressed yet; see
[distribution.md](../distribution.md) for the size budget.

## Commands

| Command | Does | Exists |
| --- | --- | --- |
| `scaffold new [dir]` | Asks the questions and writes into a new or empty directory; writes a generated project again | Yes |
| `scaffold new --default <dir>` | Takes every default | Yes |
| `scaffold new --answers scaffold.toml [dir]` | Takes answers from a file | Yes |
| `--dry-run` | Prints the plan and writes nothing | Yes |
| `scaffold doctor [dir]` | Checks a generated project's `.scaffold/` state and agent files | Yes |
| `scaffold add <platform or module>` | Adds to a project it generated, through a plan | No |
| `scaffold update` | Moves a generated project to the current version, through a plan | No |

Each command is specified in `openspec/specs/` before it is built.
