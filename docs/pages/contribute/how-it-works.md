---
title: How it works
description: From answers to files on disk.
---

One engine stands behind the questions, `--default` and an answers file.

1. **Answers.** All three give the same typed answers.
2. **Resolve.** The answers are checked against the catalog, and defaults fill
   what they leave open.
3. **Compose.** Each option maps to modules, which are put in a fixed order.
4. **Render.** The files of each module are copied with the project's name
   applied.
5. **Merge.** Parts that several modules write are merged by their format.
6. **Plan.** The result is compared with the directory, and the plan says what
   would be created, updated, kept or removed.
7. **Apply.** The files are written to a work directory and moved into place only
   when all are written. The answers and the hashes go to `.scaffold/`.

The catalog and the modules are inside the command, so generating a project
fetches nothing. The same answers and version give the same bytes.

Read more:

- [Engine overview](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/.design/engine/overview.md)
- [Composition](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/.design/engine/composition.md)
- [Merging](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/.design/engine/merging.md)
- [Plan and apply](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/.design/engine/plan-and-apply.md)
- [Decision records](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/.design/decisions/README.md)
