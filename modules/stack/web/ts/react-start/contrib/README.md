## Set up

`bun install` ends by saying that it blocked a postinstall. That is expected: Bun
does not run the install script of a package unless the project trusts it, and
`@astryxdesign/core` has one. The project installs, checks and builds without it.

## Develop

| Address | Is |
| --- | --- |
| http://localhost:3000 | The web app in `apps/web/`. Create an account there, and confirm it with the mail that was caught |

## Check

The tests in a real browser are not part of it, because they need the
containers. The first command downloads the browser, once:

```sh
bun run --cwd apps/web e2e:install
bun run --cwd apps/web e2e
```

## Where things are

| Path | Holds |
| --- | --- |
| `apps/web/` | The web app. Its [README](apps/web/README.md) explains the layout, the sign-in, and how to remove the sample pages |
