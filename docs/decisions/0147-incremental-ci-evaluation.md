# 0147: Opt-in incremental CI evaluation

- Status: accepted
- Date: 2026-12-30

## Context

The portable CI gate scans both commits in full. A change confined to the Actions graph can only affect the files that refer to what changed.

## Decision

`offing scan --ci --ci-incremental` scans, in both commits, only the changed workflow, action metadata, runtime version and lockfile paths, the files that refer to them, and what those files refer to. The decision gains an `incremental` property (see [offing.ci-decision.v1](../../schemas/ci-decision.v1.schema.json)) with the mode, fallback reasons, paths, jobs, a scope key and the duration.

It evaluates in full, and says why, when:

- a changed path is outside the Actions graph, which covers source, manifests, policy, configuration and data files;
- either commit has a repository configuration file;
- a reference holds an expression, resolves to no local file, names a manifest as a version file, or the closure holds a symbolic link;
- the mode is not Protect, which alone decides from introduced findings;
- the partial scan is inconclusive.

In incremental mode `status`, `exitCode`, `introduced` and `resolved` match a full evaluation. `existing` and `coverage` describe the scanned paths only. With `--ci-fetch-depth`, missing commits are fetched by their exact SHA in at most two attempts; the history is never unshallowed, and a commit still missing is inconclusive.

## Consequences

The flag is off by default and the output without it is unchanged. It stays opt-in until parity is shown beyond the [benchmark fixtures](../../benchmarks/ci-incremental-review/README.md).
