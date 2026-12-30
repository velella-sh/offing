# 0146: Actions lockfile facts in scan

- Status: accepted
- Date: 2026-12-30

## Context

A lockfile-only change leaves the workflow YAML untouched, so an ordinary scan shows nothing about it. The lockfile reader and comparison exist, but only `diff --upgrades` exposes them.

## Decision

`offing scan [path] --actions-lock` prints read-only lockfile facts and, with `--base` and `--head`, the lockfile changes between two local commits. With `--json` the document validates against [offing.actions-lockfile-scan.v1](../../schemas/actions-lockfile-scan.v1.schema.json). Each pin is `locked`, `uncovered` (the lockfile does not enroll its workflow) or `unknown` (the workflow is enrolled and the pin is missing or inconsistent). Nothing is resolved over the network.

The mode is separate from the lifecycle scan: it produces no findings, always exits 0 on a readable repository and does not combine with `--ci`.

## Consequences

Default scan output and Protect decisions are unchanged.
