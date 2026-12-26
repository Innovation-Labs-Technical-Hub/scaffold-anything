---
title: Answer the questions
description: The questions in the terminal, how to go back, review and stop.
---

`scaffold new` without `--default` or `--answers` asks its questions in the
terminal. `scaffold` stands for the path of the command you
[unpacked](/scaffold-anything/start/install/).

```sh
scaffold new shop
```

It asks for the name of the project first. It then asks for the directory,
unless the command line names one, and for a short name only when none can be
made from the name. The license, the copyright holder and the questions about
the stack follow. A question with one possible answer is not asked. Every
question and its values are listed under
[Questions and options](/scaffold-anything/reference/questions/).

## Keys

| Key | Does |
| --- | --- |
| Up, Down | Moves. The reason of the option under the cursor is shown |
| Space | Marks an option where several can be chosen |
| Letters | In a list, moves to the option that begins so |
| Enter | Answers |
| Esc | Goes one question back, with the earlier answer kept |
| Ctrl+C | Stops |

Set the variable `NO_COLOR` to turn colors off.

## Review

Before anything is written the command shows your answers and the plan of what
it would create, and asks whether to write the project. You can write it, go
back to the last question, or stop.

## Stopping

<!-- quotes: error.stopped, error.cancelled -->
| You | The command says | Exit code |
| --- | --- | --- |
| Press Ctrl+C | `Stopped. Nothing was written.` | 130 |
| Choose to stop at the review | `Nothing was written.` | 1 |

## Without a terminal

Without a terminal, or with `TERM=dumb`, the command cannot ask. It ends with
exit code 2 and names the two ways that need none: `--default` and
[an answers file](/scaffold-anything/guides/answers-file/).
