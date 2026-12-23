# Layout

## One repository, one shape

**Rule.** Apps are in `apps/`, back ends in `services/<name>/`, shared code in
`libs/`, agreements in `contracts/`, everything about running it in `infra/`.

**Why.** People and agents find things without asking, and a part added a year
from now has a place already.

**Checked by.** Review.

## Code is shared inside one ecosystem

**Rule.** A library is in `libs/core/<ecosystem>/` or `libs/utils/<ecosystem>/`
and is used only by code of that ecosystem.

**Why.** Every ecosystem has its own package manager and build. Two in one
directory break both.

**Checked by.** Review.

## Languages agree through contracts

**Rule.** What two parts in different languages must agree on is a schema in
`contracts/`. Both sides are generated from it or tested against it.

**Why.** Two hand-written versions of one agreement drift apart.

**Checked by.** Review.
