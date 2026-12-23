# Agent instructions

This file is the only source of instructions for every coding agent.

## Layout

| Path | Holds |
| --- | --- |
| `libs/core/` | Shared domain code |

## Commands

- `mise run check`: every check
- `mise run dev:web`: the web app with hot reload
- `mise run dev:api`: the API

## Web app

Routes live in `apps/web/src/routes`.

## API service

The domain of each module does not import its infrastructure.

```sh
## not a heading: inside a code block
```
