# kernel

What every part of the domain needs and no library provides: the time as an
argument (`Clock`), ids (`newId`), and the way a rule says no (`Refusal`). It
depends on nothing. Keep it that small: what only some modules need belongs
to them.
