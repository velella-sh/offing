---
title: "Effort estimates"
description: "How Offing estimates the hours to clear a finding, what each reason means, and how the method is checked against real receipts."
---

# Effort estimates

`offing scan` and `offing plan` give every finding an hour range: low, likely and high. It is an estimate for planning,
not a promise, and it is never a single number. The same object is `effort` in `--json`, `plan --json` and the MCP
tools, and `properties.offingEffort` in SARIF. It is computed offline, from the scan and bundled data only, so the same
repository and the same release give the same range.

```bash
npx @velella/offing scan --demo
```

## The method

`likely = 1 + breaking APIs + weight * (affected files + call sites)`

- The `1` is the time to review and verify any change.
- The weight is 0.25 hours, or 0.125 when a codemod covers the rule.
- `low` is half of `likely`. `high` is `likely` times the receipt spread, 2 unless receipts say otherwise.
- Each value is rounded to the half hour and is at least 0.5.

The weights are a starting point chosen by the maintainers. They have not yet been fitted to measured work, because no
receipt is published.

## affected-files

The files a migration for the finding is expected to edit: the declaration, every file with a recorded usage, and for a
dependency the lockfile beside it. It is the [plan touch set](PLAN.md#touch-sets).

## breaking-apis

The distinct deprecated symbols the scan found in source, and the number of places that use them. Zero means the scan
recorded no usage, not that none exists.

## codemod

Whether a bundled `offing fix` codemod declares the finding's rule. The codemod can still refuse a site it cannot repair
exactly, and a codemod that only raises a version pin does not rewrite the code that the new version breaks.

## receipts

Published results of earlier migrations for the same rule, counted as in
[merge confidence](spec/merge-confidence/v1.md). With too few receipts the spread stays 2. With enough, a pass rate of
80% or more gives 1.5 and a rate under 50% gives 3. A receipt does not record hours, so it widens or narrows the range
but does not move `likely`.

## Review against real receipts

Before each release, a maintainer reads the receipts published since the last one, compares each migration's actual
work with the range Offing gave for it, and records the result in the release issue. A weight changes only through a
pull request that changes this page and `src/effort.ts` together, and the release notes say so.
