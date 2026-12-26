---
title: Questions and options
description: Every question with its key, values, default and reason.
---

The key is what an answers file and the command use for a question. What an
answers file leaves out takes its default.

In the terminal, `scaffold new` asks for the name of the project first, then for
its directory unless the command line names one, then for the license and the
copyright holder, then the rest in the order below. A question is asked only
when a tested option for it exists.

## The project itself

Their defaults come from the directory. The short name is asked only when none
can be made from the name.

| Key | Is | Default |
| --- | --- | --- |
| `project.name` | The name of the project | The name of the directory |
| `project.slug` | The short name packages and paths use | Made from the name |
| `project.copyright_holder` | Who holds the copyright | `The <name> authors` |
| `project.year` | The year of the copyright notice | The year the project is created. It is not asked |

The name and the copyright holder are one line of up to 100 characters. The
short name has up to 50 lowercase letters, digits and single hyphens, and starts
with a letter. The year is a number from 1900 to 9999.

<!-- generated: questions -->
