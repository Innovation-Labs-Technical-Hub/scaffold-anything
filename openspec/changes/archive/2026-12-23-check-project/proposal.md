## Why

A user needs to know whether a generated project is still in the state the
tool can work with, and what a killed run left behind.

## What Changes

- `scaffold doctor` reads a generated project and reports; it never writes.

## Capabilities

### New Capabilities

- `project-check`: what `scaffold doctor` reports.

## Impact

One command that reuses the plan and agent-files crates.
