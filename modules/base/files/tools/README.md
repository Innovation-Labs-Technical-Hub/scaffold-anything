# Tools

The checks of the repository itself, apart from the code of its apps and
services. They need Node.js, and `npm ci --prefix tools --ignore-scripts` once.

| File | Does |
| --- | --- |
| `agent-files.mjs` | Compares the files coding agents read with their source, and copies them |
| `specs.mjs` | Validates `openspec/` with the pinned OpenSpec |
| `package.json` | Names the commands and pins what they need |

`npm --prefix tools run check` runs both checks. The override in
`package.json` replaces a dependency of OpenSpec that has known
vulnerabilities; remove it once OpenSpec asks for a newer version itself.
