# TypeScript

## A module has layers, and they point inwards

**Rule.** In `services/<service>/modules/<module>/src/`, `domain/` imports only
itself and the kernel. `application/` imports the domain and what other modules
export; what it needs from outside is a port, an interface it defines itself.
`adapters/` implement the ports and speak HTTP and SQL.

**Why.** The rules of the business outlive the framework and the database, and
can be tested in milliseconds without either.

**Checked by.** `bun run boundaries` (`domain-stands-alone`,
`application-knows-no-adapter`).

## A module has one door

**Rule.** Other modules import a module's `src/index.ts` and nothing else of
it. Only the service itself puts modules together, through their
`src/module.ts`. No module reads the tables of another one.

**Why.** What nobody outside can use can be changed without asking anybody.
This is what allows a module to become a service of its own later.

**Checked by.** `bun run boundaries` (`module-public-entry`,
`module-wiring-by-the-service`, `service-uses-module-exports`).

## A module reaches for nothing

**Rule.** A module gets the database, the time and every other system as an
argument. It uses no `fetch`, `process`, `Bun` or global object, no dynamic
import, no `eval`, and imports only what `.dependency-cruiser.cjs` lists.

**Why.** What a module takes for itself cannot be replaced in a test, does not
show in a review, and leads around the borders above.

**Checked by.** `bun run lint` (`biome.jsonc` and
`tools/lint/module-syntax.grit`) and `bun run boundaries`
(`module-imports-from-a-short-list`, `module-imports-are-static`).

## Checks are not switched off inside a module

**Rule.** A file of a module has no comment that silences Biome or TypeScript.
Elsewhere such a comment gives its reason on the same line.

**Why.** One silenced line is enough to lead around a border, and it is easy to
overlook in a long change.

**Checked by.** `bun run lint` (`tools/lint/silenced-checks.mjs`).

## Services are put together by hand

**Rule.** Functions and classes take what they need as arguments, and
`services/<service>/src/` calls them in plain code. There is no container for
dependency injection.

**Why.** A reader can follow who gets what, and a mistake is a type error
instead of a surprise when the service starts.

**Checked by.** Review.
