# Phase 08: Terraform and production services

Depends on: phase 05. Status: pending.

## Context

Rows H3-H7: Terraform for AWS, GCP and on-premise k3s (also run with
OpenTofu), Keycloak, OpenTelemetry with Grafana, Loki and Prometheus, Valkey,
SeaweedFS or R2.

## Requirements

- `infra/terraform/<target>/` per target, validated and planned in CI
  against no real account (`validate`, `plan` with mocked providers or
  LocalStack where possible).
- Compose services and Terraform modules for each production service.
- AGPL services documented in the generated README.

## Acceptance criteria (a person can check)

- `tofu validate` and `terraform validate` pass for every target in CI.
- `docker compose up` starts the observability stack and a request to the
  API appears as a trace in Grafana.
- Switching the cache from Valkey to Redis changes only the compose file and
  one environment key.

## Risk and rollback

Risk: real cloud deploys are not tested in CI; a manual release check covers
one target per release. Rollback per module.
