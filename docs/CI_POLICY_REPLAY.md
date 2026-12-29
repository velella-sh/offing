---
title: Measure policy impact with CI replay
description: See which historical changes would block under Observe, Protect or Enforce before enabling a CI policy.
---

# Measure policy impact with CI replay

```bash
offing diff --replay --last 100 --json
offing diff --replay --last 50 --protect medium,high,critical
offing diff --replay --compare prior.json --json
```

Local replay walks first-parent commits from the checked-out revision. The most
recent changes come first. Root and shallow boundaries are unknown, and the
blocking fraction uses only changes Offing evaluated. Current settings, Offing
version, evaluation day and Ebb data version apply throughout the run.

Observe reports findings. Protect counts changes with a new finding at or above
its threshold after configured suppressions. Enforce evaluates current rules
and the configured severity over the full head snapshot. Its default severity
is high. Recommendations are advisory. Each JSON report includes
`replayBenchmark`, an optional attachment that a proposal renderer can carry
with the same counts and Ebb provenance.

Use `--budget-ms` and `--concurrency` to limit scanning. The defaults are
120,000 milliseconds and two concurrent samples. Replay saves scan evidence
to Offing's cache and reuses it when the revisions, engine, UTC day, data,
configuration, baseline and policy match. The reported median and p95 measure
scan work on this runner. A warm run with no new scans has no scan percentiles.

`--remote github:OWNER/REPOSITORY` or `--remote gitlab:GROUP/PROJECT` explicitly
requests recent merged PRs or MRs from the named provider. This path requires
`gh` or `glab` and Git HTTPS access to the named repository. Inaccessible objects
appear as unknowns. Provider acquisition has a separate 60-second limit before
the scan budget begins. Omit `--remote` to replay the local Git history offline.

Replay exits 0 when it completes with at least one evaluated change, 3 when
the scan budget expires or no change can be evaluated, and 5 when a sample
could not be processed due to an execution error. Usage errors exit 2. Policy
blocks appear in the report and do not make a completed replay fail.

See the [sampling and attachment contract](CI_POLICY_REPLAY_CONTRACT.md) and
the [versioned JSON schema](../schemas/policy-replay.v1.schema.json).
