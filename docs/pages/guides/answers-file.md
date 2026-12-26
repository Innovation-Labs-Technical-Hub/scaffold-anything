---
title: Use an answers file
description: Give the answers in a TOML file, for scripts and coding agents.
---

An answers file gives the answers without a terminal. It is TOML:

```toml
schema = 1
platforms = ["backend"]

[project]
name = "Order Desk"
```

`schema = 1` is the number of the format and has to be there. Every other key
answers a question; what is left out takes its default. The keys are listed
under [Questions and options](/scaffold-anything/reference/questions/). Under
`[project]` you can give `name`, `slug`, `copyright_holder` and `year`. Without a
directory on the command line, the project goes into one named after it, here
`order-desk`.

The command refuses a key it does not know, a value it does not offer, and a
key of a question that your other answers do not ask. It then writes nothing
and ends with exit code 1. `--answers` cannot be used together with `--default`.

## Every offered combination

<!-- generated: creation -->

## The answers stored in a project

A project keeps its answers in `.scaffold/answers.toml`. You may format that
file or add comments. Do not change an answer or `[generator]` there: `scaffold
new` then refuses the project and writes nothing. For other answers, create
another project.

**Not released yet:** version 0.0.2 does not refuse. It replaces and deletes files
to fit the changed answers, and writes its own version next to a formatted file.

## In scripts and coding agents

`--default` and `--answers` ask nothing. Read the exit code to see what
happened: the list is under
[Commands](/scaffold-anything/reference/commands/). Some sets of answers have no
tested lock file. The command then says so, and the project's CI fails until you
run the setup once and commit the lock file that appears.
