# Report: engine and generated baseline

Date: 2026-12-23. Branch `engine`, phase 01 of the roadmap.

## Outcome

`scaffold new demo --default`, the questions in the terminal and an answers
file all create the same, checked, empty monorepo baseline. Applying a plan is
safe against kills, a full disk, closed directories, links and runs at the
same time, as far as Linux can show it. Windows and macOS have not been run.

The final commit is named in the message that hands this over: the branch is
rebased after this report is written, which changes every commit id.

## Acceptance criteria

| Criterion | How it was checked | Result |
| --- | --- | --- |
| `scaffold new demo --default` writes the baseline, twice the same bytes | By hand with the real binary, with different `TZ`, `LANG` and `HOME`: `diff -r` is empty, 62 files. Test `the_same_answers_give_the_same_bytes` | Met |
| Terminal, `--default` and `scaffold.toml` give identical trees | Test `the_terminal_the_defaults_and_a_file_give_the_same_project`, which answers through a pseudo-terminal | Met |
| A non-empty directory is refused and unchanged | By hand: exit code 1, `ls -la` before and after is the same. Test `a_directory_with_files_is_refused_and_unchanged` | Met |
| An edited file is a conflict: the edit stays, `<name>.scaffold-new` is written | By hand with `README.md`: exit code 3. Test `an_edited_file_is_kept_and_the_new_version_lies_next_to_it` | Met |
| A kill during apply leaves the target unchanged | Tests kill the process at every step and at many moments, for new and for existing targets; the reader's own harness did the same at every system call (below) | Met, see the note |
| The project passes its own OpenSpec validation and agent-files check without `scaffold` | Tests run both with Node.js alone and an empty search path; `cargo xtask combinations` installs the tools of each tested combination and runs its checks | Met |
| `cargo xtask check` passes; every scenario has a test | `cargo xtask scenarios` fails when a scenario has no test | 105 scenarios, each with a test; the last full run is in the message |

**Note on kills.** A new project appears by one rename, so it is absent or
complete. A directory that already has content cannot be replaced in one step.
There, a journal is written first, and after a `kill -9` the next
`scaffold new` puts everything back before it does anything else. Until then
the directory can be half changed; `scaffold doctor` says so. An error or
Ctrl+C is undone at once.

## What the independent reader found

A subagent that wrote none of the code read the diff against the specs and
attacked the real binary, with a library that kills it or fails it at a chosen
system call. It did this three times; the second and third round were on the
fixes of the one before.

| Round | What it proved | State |
| --- | --- | --- |
| 1 | Links in the work directory or among the skill copies led writes outside the project; a stray file hid a killed run; files that appeared while the questions were open were not seen; a directory swapped in at the last moment was lost; permissions of updated files were reset; smaller items on leftovers, signals and names | Fixed |
| 2 | **Critical:** with several runs at once on an existing project, the undo of one deleted files another had written (10 of 325 projects damaged). Also: restoring failed on a full quota; a directory of somebody else was taken for the tool's; the agent check crashed on a file in place of a copy; a crafted journal removed empty directories outside; two false reports | Fixed |
| 3 | The critical one is closed: no damage in 820 rounds of simultaneous runs, 160 of them with random kills. Five items of low severity: a directory of somebody else holding a `journal.toml` had its `lock` overwritten; the agent check crashed on a directory in place of a copy; a stray file made a fresh repository count as full; the owner check could be skipped; a refused lock left a file | Fixed |

What the reader ran, over all rounds: about 2,070 runs killed at a chosen
system call, and about 3,070 more killed while changing a directory, most of
them with the restore killed as well. In every round an error or a stop
signal was injected at each of about 400 points. None of these lost a file;
the losses it proved are the ones in the table.

The fixes of round 3 were not read by the reader again. I repeated the
reproductions and ran the reader's own programs on the new binaries: 414
single kills, 587 kills of which 382 also killed the restore, and 220 rounds
of simultaneous runs, 60 of them with kills. Nothing was lost or left over.

With the fixes for simultaneous runs switched off, three tests fail, so the
tests do see that error.

## What changed in the design, and why

- **Two ways to apply.** A rename cannot fill the current directory, a mount
  point, a fresh `git init` or an existing project. Those use a journal and a
  work directory inside the target (`.design/engine/plan-and-apply.md`).
- **The work directory is recognised by its content, never by its name.** A
  cloned project could bring a directory of that name with links in it.
- **The plan is compared again under the lock.** Two runs can plan at the same
  time.
- **Exit code 3** means done, with changed files kept, so scripts notice.
  There is no `--yes`: `--default` and `--answers` never ask.
- **No three-way merge.** Its base would be the output of the previous
  version, which needs that version's modules.
- **`scaffold new` on its own project** writes it again from the stored
  answers and refuses other answers. Changing a choice belongs to later
  commands.
- **Versions are compared, not substituted.** Module sources stay real
  projects that build as they are; a version that differs from the catalog
  is refused.
- **Questions live in the catalog**, not in code, so a new stack adds no
  engine code.
- **Libraries always have the ecosystem level** (`libs/core/ts/…`), also with
  one language: decisions 0011 and 0024, accepted by the owner.
- **OpenSpec gets a dependency override.** Version 2.4.2 pulls in a package
  with known vulnerabilities. With the override, `npm audit` reports none
  (three of high severity before), here and in generated projects.

## Not proven

- **Windows and macOS.** Nothing was run there. Path rules (reserved names,
  characters, case) are covered by unit tests on Linux. Renaming, locking and
  links behave differently on Windows and need a run before a release.
- **CI on GitHub.** The workflow runs the same command as here, but has not
  run on this branch.
- **Power loss.** Files are not synced one by one; the design says so.
- **A full disk** was simulated with a small in-memory file system or a file
  size limit, never with a really full disk.
- **Names that differ only in case** on a file system that ignores case: the
  engine refuses them in one tree, but a rename of a file between versions is
  untested. It matters for the later `update`.
- **File systems that refuse `chmod`.** There an updated file loses the
  permissions the user gave it: a private file can become readable for others.
  This is accepted so that such file systems work at all.
- **Hostile users in a shared directory.** The reader suspects, without proof,
  that another user could exchange prepared files after the owner check.
- **Nested agent files** (an `AGENTS.md` in a subdirectory) are not checked.
- **OpenCode** reads both skill directories; whether it lists a skill twice
  was not tried.

## Side effects outside the worktree

- **Skills in the home directory.** An early `openspec init` in a test
  directory installed seven OpenSpec skills for the whole user account:
  `openspec`, `openspec-apply-change`, `openspec-archive-change`,
  `openspec-explore`, `openspec-propose`, `openspec-sync-specs` and
  `openspec-update-change` in `~/.agents/skills/`, a link to each in
  `~/.claude/skills/`, and `~/.agents/.skill-lock.json`. That OpenSpec writes
  there was not expected. Nothing was deleted: whether one of them was there
  before cannot be excluded, so that is the owner's decision. Generated
  projects carry the setting that keeps OpenSpec inside the project, and
  `AGENTS.md` warns about it.
- Build output, tools and test projects are in `~/.cache/scaffold-anything/`.
- Two small files were written to `/tmp` by mistake and removed at once.

## Questions

1. May the seven skills, their links and the lock file in the home directory
   be deleted?
2. A user can choose answers whose parts are all tested, but not in exactly
   that set, so no stored lock file fits. Phase 02 has the first
   dependencies: should such a project start without a lock file, or should
   the question flow offer only exact sets?
