---
title: CI policy replay contract
description: Sampling, provenance and proposal evidence for Offing CI policy replay.
---

# CI policy replay contract

Replay applies today's policy and one pinned Offing, Ebb data, scan configuration and
evaluation time to historical code. It estimates policy impact on the selected history.
It carries no claim about which policy or lifecycle status applied on the original date.

## Sampling

- Local mode takes up to the requested number of commits in first-parent order from
  the resolved tip, newest first. It compares each commit to its first parent,
  including merge commits and reverts. Each revert is a separate change. The unit is a
  commit even when its message mentions a pull request.
- A root commit is unknown because it has no base. A shallow boundary is unknown
  because its parent history is unavailable. The requested count is a limit on
  selected candidates and includes unknowns.
- Remote mode requires an explicit request for one authorized GitHub or GitLab
  repository. Its units are PRs or MRs. Order them by most recent merge time, breaking
  ties by descending request number. Use the provider's recorded base and head commit
  IDs for the change. Preserve a reason for missing base or head objects. Count each
  provider repository and request number once and record subsequent occurrences as
  duplicate exclusions. Local mode uses only objects already available in Git.
- Resolve movable references to full commit object IDs before scanning. Keep the
  ordered sample identities and ranges with the report. Record exclusions and
  unknowns even when there are no evaluated changes.

## Counts and optional proposal evidence

All policy variants share the same evaluated denominator. Only changes with a
completed evaluation contribute to it. Report unknown, excluded, no-data,
unsupported, error and pending counts separately. A zero denominator has no
percentage. Each policy count is the number of evaluated changes that would block.

An optional `replayBenchmark` carries provenance, counts, scan timing and stop
reason from the replay. It can be omitted from a proposal. When present it carries
the same policy parameters, counts and Ebb data version as the underlying report.
Timing covers scan work, with median and p95 left empty when there were no scans.
Cache hits and scans are separate sample counts. The runner fields identify the
environment where this execution took place.

For a policy comparison, align the ordered sample identities and ranges,
evaluation time, Ebb data version and scan configuration. Compare a different policy,
baseline or engine only when that dimension is the declared change and the other
inputs align. A mismatch needs an explicit reason before comparing figures.
