# database

How this project reaches PostgreSQL. It has three entries:

| Import | For | Gives |
| --- | --- | --- |
| `@repo/database` | Modules | `defineTable`, columns, conditions, and the type `Database`: the only door to rows |
| `@repo/database/service` | The service that puts modules together | Connections, `openDatabase`, migrations |
| `@repo/database/testing` | Tests | A database of its own per test file, used with the rights of the service |

`src/scope.ts` decides which rows a `Database` shows.
