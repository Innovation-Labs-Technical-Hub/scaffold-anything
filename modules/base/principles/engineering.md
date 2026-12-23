# Engineering

## Tests come with the behavior

**Rule.** Every scenario in a spec has an automated test, committed with the
change that introduces it. A corrected bug has a test that failed before.

**Why.** A promise without a test is broken by the next change without anyone
noticing.

**Checked by.** Review.

## Dependencies are chosen and pinned

**Rule.** A new dependency needs a reason in its commit. Versions are exact and
lock files are committed. No `latest`, no floating tag.

**Why.** Every dependency is work and risk for years, and a floating version
changes the project on a day nobody chose.

**Checked by.** Review.

## Units are small and named for what they hold

**Rule.** A file or package has one reason to change and a name that says what
it holds. `utils`, `helpers`, `common` and `misc` are not such names; the
directory `libs/utils/` holds libraries that each have one.

**Why.** Things without a clear name collect what fits nowhere else.

**Checked by.** Review.
