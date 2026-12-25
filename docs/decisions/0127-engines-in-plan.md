# 0127: Show the runtime target version and upgrade path in `offing plan`

## Context

Choosing the target version and the path to it is Offing's job. Both engines lived in Ebb
([velella-sh/offing#1655](https://github.com/velella-sh/offing/issues/1655)).

## Decision

Offing owns `optimizeSupport` and `upgradePaths`, ported from Ebb `v0.3.0` and split into modules to meet the
quality targets. Their result identifiers become `offing.support-optimizer.v1` and `offing.upgrade-paths.v1`.
Neither is exported from the package root and neither adds a command.

`offing.plan.v1` gains an optional `upgrades` array for Node.js and Python lines that have ended or end within 180
days. The candidate versions are the first release of each line in Ebb's bundled data, so the command stays offline.
An entry with incomplete evidence says `complete: false`.

## Consequences

The change is additive: a plan without an ending runtime is unchanged. Other runtimes need release-line start dates in
Ebb first. The MCP tool `plan_migrations` does not return `upgrades`.
