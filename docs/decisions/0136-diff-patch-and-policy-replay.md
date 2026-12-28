# 0136. Diff patch review and CI policy replay contracts

Status: accepted

## Context

Users need to review a proposed patch without staging it and measure how a CI policy would apply to historical changes.

## Decision

Keep the existing `offing.diff.v1` ref comparison. Add mutually exclusive
`--patch`, `--stdin` and `--replay` modes. Patch review uses
[`offing.patch-review.v1`](../../schemas/patch-review.v1.schema.json), records
the resolved base and coverage, and reports unsupported input and apply conflicts
separately. The reviewed repository stays untouched. An optional repair is
marked verified after application and a second scan.

Replay uses [`offing.policy-replay.v1`](../../schemas/policy-replay.v1.schema.json).
Its reusable evidence is evaluated through
[`offing.ci-decision.v1`](../../schemas/ci-decision.v1.schema.json). A decision
has one of five statuses. Pass and report-only exit 0, policy-fail exits 1,
inconclusive exits 3 and error exits 5 when a caller enforces the decision.
Replay records simulated policy failures and uses its own coverage exit status.

Replay pins current data and policy per run. It reports source, range, evaluated
denominator, unknowns, omissions and scan timing. A proposal can include the
report's optional benchmark. Remote acquisition requires an explicit provider.

## Consequences

Consumers can distinguish a clean result from missing input, unsupported
coverage or failed execution. Additive fields can be introduced while readers
that depend on a particular version continue to validate the documented shape.
