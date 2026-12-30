# 0150: Judge OS packages with Ebb's distribution claims

Date: 2026-12-30

## Context

Offing judged most OS packages at distribution level. Ebb ships claims for packages whose support differs from their distribution, which Offing did not read.

## Decision

For each installed or pinned package, Offing matches Ebb's `distribution` claims against what the repository states: distribution, release, version, architecture, and the RPM Application Stream. A scope fact the repository cannot state (an APK repository, an Ubuntu release stream) matches any claim; the version already decides. A claim wins over a distribution rule. Every date comes from the claim.

## Consequences

Findings can carry a claim id as their rule id. A package Ebb claims as supported with no end date is no longer listed as `no-data`. A package supported until a future date is a `low` finding.
