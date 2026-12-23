# Answers files

One schema, two uses: the input file that scripts and agents write
(`scaffold.toml`), and the state the generated project keeps
(`.scaffold/answers.toml`). The second is the first plus what the tool filled
in.

## Input: `scaffold.toml`

```toml
# scaffold.toml (example)
schema = 1

[project]
name = "Order Desk"
# Optional; derived from the name when absent.
slug = "order-desk"
license = "MIT"
copyright_holder = "Acme Ltd"

[baas]
use = false

[[platform]]
kind = "backend"
stack = "default"        # or explicit choices below

[[platform]]
kind = "web"
framework = "react.tanstack-start"
ui = "astryx"

[[platform]]
kind = "mobile"
mode = "native"          # native | hybrid

[backend]
provider_agnostic_integrations = true
tenancy = "shared-schema"

[infrastructure]
deploy = "cloudflare"
terraform = ["aws"]

[agents]
targets = ["claude", "codex", "antigravity", "opencode"]
```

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
the same bytes. `scaffold add` appends answers; `scaffold update` keeps the
answers and changes `[generator]`.

## Versioning

`schema` is an integer. A tool that reads an older schema migrates it in
memory and writes the new schema only as part of an applied plan. A tool that
reads a newer schema refuses and names the version needed.
