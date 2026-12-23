# Containers

`compose/` holds one Compose file for each part that runs in development. The
root `compose.yaml` lists them under `include:` and holds nothing else.

Each app and service keeps its own `Dockerfile` next to its code.
