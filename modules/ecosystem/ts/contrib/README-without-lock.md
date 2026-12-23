## Lock file

This project was generated without `bun.lock`, because its exact set of
options is not one that comes with a tested lock file. The versions of the
direct dependencies are pinned; what those bring with them is chosen by the
first install.

1. Run the setup above once. It writes `bun.lock`.
2. Commit `bun.lock`. The project's CI fails until it is there.
3. Delete this section.
