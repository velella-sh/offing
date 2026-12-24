# 0123: Estimate the effort of each finding as an hour range

## Context

A finding says what is at risk and where, not how much work it is. The `scan`, `plan`, SARIF and MCP outputs are public
contracts.

## Decision

Each finding, and each plan item, carries an optional `effort`: `lowHours`, `likelyHours`, `highHours`, `affectedFiles`, one reason per input (affected files, breaking APIs, codemod, receipts) and a link to the
method. SARIF holds the
same object in `properties.offingEffort`. It is computed offline from the scan and bundled data, by the method in
[docs/EFFORT.md](../EFFORT.md). It is always a range, never a single number.

## Consequences

The schema changes are additive. MCP answers that carry whole findings are larger, so the size cap cuts them sooner.
`list_deprecations` stays compact and does not carry the field. A release that changes a weight changes the numbers
for the same repository, so the release notes must say so.
