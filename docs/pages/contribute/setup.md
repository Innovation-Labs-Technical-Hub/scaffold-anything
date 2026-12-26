---
title: Set up and check
description: Clone the repository, install what it needs and run every check.
---

The tools and their versions are listed in
[CONTRIBUTING.md](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/CONTRIBUTING.md). Read
[AGENTS.md](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/AGENTS.md) first.

```sh
git clone https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything.git
cd scaffold-anything
npm ci --ignore-scripts
npm ci --ignore-scripts --prefix docs
cargo xtask check
```

`cargo xtask check` runs every check, in the order CI runs them, and stops at
the first failure. Each step also runs alone, for example
`cargo xtask clippy`. The steps and what makes each fail are in
[CONTRIBUTING.md](https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything/blob/main/CONTRIBUTING.md#checks).

To create a project with the code you have:

```sh
cargo run -p scaffold-cli -- new ../demo --default
```

To read this site as you work on it:

```sh
cargo xtask docs
npm --prefix docs run preview
```
