# Core libraries

Domain and application code that several apps or services share. A library goes
into the directory of its ecosystem, also when there is only one:
`libs/core/ts/<name>/`, `libs/core/go/<name>/`, `libs/core/python/<name>/`.

Code is shared inside one ecosystem only. What two languages must agree on is
a schema in [`contracts/`](../../contracts/README.md).
