---
title: Make the project your own
description: What to change first in a new project, and how to add a package.
---

Every file of the project is yours to change. Commit it as it was written, so
that you can see and undo what you change. In the project:

```sh
git init
git add --all
git commit -m "chore: start the project"
```

## What to change first

| To change | Edit |
| --- | --- |
| The license or the copyright holder | `LICENSE` |
| The rules for people and agents | `.principles/` and `AGENTS.md` |
| Why the project is built this way | `.design/decisions/0001-starting-choices.md`, or a new record beside it |
| Colors and fonts of the web app | The theme that `apps/web/src/styles/app.css` imports |
| The texts of the mails | `services/api/src/identity/mail.ts` |
| The sender of the mails | `MAIL_FROM` in the [settings of the service](/scaffold-anything/reference/settings/) |

To see the components of the web app one by one, run this and open
<http://localhost:6006>:

```sh
bun run --cwd apps/web stories
```

## Add a package

Name the part that uses it and pin the version:

```sh
bun add --cwd apps/web --exact clsx
```

Commit `bun.lock` with it, then run `mise run check`.

## Without scaffold

The project runs, builds and passes its checks without `.scaffold/`. If you
delete that directory, `scaffold new` and `scaffold doctor` no longer know the
project, and you can no longer
[update it](/scaffold-anything/guides/preview-update/) with them.
