# Answers files

One schema, two uses: the input file that scripts and agents write
(`scaffold.toml`), and the state the generated project keeps
(`.scaffold/answers.toml`). The second is the first plus what the tool filled
in.

## Input: `scaffold.toml`

```toml
# scaffold.toml (example; which keys exist depends on the catalog)
schema = 1
platforms = ["backend", "web"]
services = ["api", "worker"]

[project]
name = "Order Desk"
# Optional; derived from the name when absent.
slug = "order-desk"
copyright_holder = "Acme Ltd"
license = "mit"

[baas]
use = "no"

# A question asked once for each service has the service in its key.
[service.api]
language = "ts"

[service.worker]
language = "go"
```

The key of an answer is the id of its question (`service.framework`, for one
service `service.api.framework`). The crate `answers` reads the file without
knowing the questions; the crate `questions` refuses what does not fit them.

Rules:

- unknown keys are errors, with the closest known key suggested;
- an option that exists but is not offered (untested combination) is an error
  that says so;
- missing answers take defaults, exactly as `--default` would;
- the file never contains secrets; keys of a backend-as-a-service are set in
  the generated project's environment, not here.

## State: `.scaffold/`

```text
.scaffold/
  answers.toml   the full answers after defaults, plus:
                   [generator] version = "0.4.0", catalog = "<hash>"
                   [project] year = 2026   (fixed at first generation)
  files.toml     path, sha256 and owning module of every file the tool wrote
```

`answers.toml` is complete: feeding it back with the same tool version gives
the same bytes. Without a year in the answers the current one is used and
stored; that is the only clock in the tool, and it is read by the command, not
by the engine. Its comments and format are the user's, its answers are not:
`scaffold new` refuses other ones. `scaffold add` (later) appends answers; `scaffold update`
(later) keeps the answers and changes `[generator]`.

## Versioning

`schema` is an integer, 1 today. Another number is refused with the number this
version reads. When there is a second schema, a tool that reads the older one
migrates it in memory and writes the new one only as part of an applied plan.
