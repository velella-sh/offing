# 0137. Run the portable CI decision on provider event commits

Status: accepted

## Context

The existing Action and GitLab Component have provider-specific gates. The CI
decision defined in [0136](0136-diff-patch-and-policy-replay.md) already supports
the three policy modes and five outcomes.

## Decision

Expose the existing decision schema through an opt-in repository scan, the
GitHub Action, and the GitLab Component. Each route supplies event metadata and
a commit pair to the same evaluator. Keep the existing default Action and
Component modes for installed callers.

Add optional event, coverage, policy digest, and data provenance fields to the
v1 decision. A full scan records the head and provenance in those fields even
when no comparison context exists. Reports are produced from the same
evaluation, including on policy failure. An unavailable comparison emits an
inconclusive decision without a success-shaped Code Quality report.

Provider-supplied commit IDs are resolved offline by default. Allow bounded
acquisition from the checkout's existing origin only on explicit request.
Compare the combined scope for GitHub merge groups and GitLab merge trains.

## Consequences

The [portable CI gate guide](../spec/universal-ci-gate/v1/README.md) defines
event mapping, compatibility, exit codes, and the external verification entry.
