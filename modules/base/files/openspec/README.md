# Specs

What Scaffold Sample does, as requirements with scenarios. `specs/` holds what
is true today, one directory for each capability. `changes/` holds proposals:
why, what changes in the specs, and the tasks. A finished change moves its
requirements into `specs/` and itself into `changes/archive/`.

The skills in [`.agents/skills/`](../.agents/skills) that begin with `openspec`
lead through these steps. `npm --prefix tools run check:specs` validates the
specs and every open change.
