---
title: Create your first project
description: One command writes a project with every default.
---

`scaffold` below stands for the path of the command you
[unpacked](/scaffold-anything/start/install/).

## Create it

```sh
scaffold new shop --default
```

The command takes the default of every question and writes the directory
`shop`. It writes only into a new or empty directory, a fresh Git repository,
or a project `scaffold` generated. In such a project it writes again what is
missing or outdated; a file you changed is kept, the new version is written next
to it with the ending `.scaffold-new`, and the command ends with exit code 3.

For a new project it prints its answers and what it creates, and ends with:

<!-- generated: created -->

Without `--default` and `--answers`, it asks the questions of a new project in
the terminal. See
[Commands](/scaffold-anything/reference/commands/) for every argument and option.

## What appears

At the top of `shop`:

<!-- generated: top-level -->

[Project layout](/scaffold-anything/reference/layout/) says what each part
holds.

## Tools you need next

`scaffold` itself needs none of these. Setting up and running the project does:

<!-- generated: tools -->

The versions are those the project names in its `mise.toml`, and
[mise](https://mise.jdx.dev) can install all of them but Docker.

## Next

[Set up and run it](/scaffold-anything/start/run/).
