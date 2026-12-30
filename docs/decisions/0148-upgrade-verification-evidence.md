# 0148: Verify migration checks and runtime support coverage

- Status: accepted
- Date: 2026-12-30

## Context

An upgrade may weaken relevant validation without leaving outdated references.
Manifest compatibility, configured CI coverage and successful runs answer
different questions. Offing needs to preserve these distinctions in local
diffs and read-only job summaries.

## Decision

Add optional evidence to [upgrade review v1](0145-upgrade-review.md) under
**verification**. The [evidence specification](../spec/migration-evidence-review/v1.md)
defines the source locations, reason codes, versioned support declaration
and independent run and proof states. A verified merge result supplies the
destination and result commits for the added evidence.

## Consequences

The advisory report can be produced from local Git objects. Configuration
and manifest constraints carry no run result. Policy decisions and process
exit codes still follow the existing Protect evaluation.
