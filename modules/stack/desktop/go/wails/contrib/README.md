## Develop

The desktop app talks to the API through the web app, so both have to run. In a
second terminal:

```sh
bun run --cwd apps/desktop start   # makes the screens and opens the window
```

## Where things are

| Path | Holds |
| --- | --- |
| `apps/desktop/` | The app for Linux, macOS and Windows. Its [README](apps/desktop/README.md) says what a system needs for it, how the sign-in works, and how to make the program for others |
