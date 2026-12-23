# Back end

## Data goes through one door

**Rule.** Modules read and write through the `Database` they are given.
Tables are declared with `defineTable`. Raw SQL and the driver stay in
`libs/core/ts/database/`.

**Why.** Whatever holds for every query, such as whose rows are visible and
what an error may say, is decided once and cannot be forgotten in one place.

**Checked by.** `bun run boundaries` (`database-only-through-the-door`).

## Every row has an owner

**Rule.** Who asks comes from the session, never from the request. A use case
gets the user as an argument, a query names them, and a row of somebody else
is answered as if it did not exist.

**Why.** An id in an address can be guessed or shared. A different answer for
"not yours" tells that the thing exists.

**Checked by.** The tests of the modules and of the service, with two users.

## Only named callers change something

**Rule.** A request that changes something comes from the web app or from an app
named in `APP_ORIGINS`. The service sends no header that allows other websites,
and links in mails lead to the web app only.

**Why.** A browser sends the session along whoever asks for it, so the service has
to know who asked. A link with a session in it belongs to whoever can open it, and
on a phone every app can claim a scheme.

**Checked by.** The tests of the service, which try each way in.

## The service has few rights

**Rule.** The service runs with a role that reads and writes rows, and owns
nothing. Migrations run with another role, before the service starts.

**Why.** Whoever finds a hole in the service must not be able to change the
tables or switch off their policies.

**Checked by.** The service refuses to start with a stronger role; its tests
try it.

## Refusals explain, defects do not

**Rule.** A rule that says no throws a `Refusal` with a stable code. Every
other error is answered with status 500 and no detail. The log has neither
personal data nor the values of a statement.

**Why.** A client can act on a code. The detail of a defect helps mostly those
who look for one, and a log is read by more people than the database.

**Checked by.** The tests of the service, which search the log.

## Migrations are history

**Rule.** A change of a table comes with a new migration. One that is merged
is not changed any more.

**Why.** It has already run somewhere.

**Checked by.** The tests of the service compare the tables with the
migrations.
