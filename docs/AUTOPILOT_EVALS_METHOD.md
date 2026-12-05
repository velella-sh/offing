---
title: Autopilot evaluation method
description: How Offing selects a pinned repository, plans one migration, and accounts for its outcome.
---

# Autopilot evaluation method

The [public cohort](https://github.com/velella-sh/offing/blob/main/benchmarks/autopilot-evals/cohort.json)
covers 50 public repositories and all nine built-in test runners. Each row pins a
full repository commit, a successful upstream test job at that commit, one Linux
test command proposed by Offing, and a reviewed finding with a migration packet.

The committed results illustrate the method using
[synthetic replay cases](https://github.com/velella-sh/offing/tree/main/tests/fixtures/autopilot-evals/recorded).
The evaluation of the public cohort with a released package and its run records
are tracked in [#948](https://github.com/velella-sh/offing/issues/948).

## Selection and run limits

The [selection record](https://github.com/velella-sh/offing/tree/main/benchmarks/autopilot-evals#public-repository-cohort)
requires a public, active, unarchived original repository, a successful
upstream test job at the chosen commit, and a reviewed corpus finding that
supplies migration and verification steps. The row also records the wave that
contains the finding in the frozen scan. Select it with `--finding <id>` to
attempt that finding alone and retain its recorded wave. Selecting a wave by
number can include other findings and changes the attempted edit scope.

The upstream test job establishes historical eligibility. A real attempt
requires its own approved test command and a fresh baseline. Record a
preflight exclusion separately from an attempted migration. A budget stop,
remaining finding, failed verification, or exhausted replay stays visible in
the results with its last failure evidence.

The cohort includes 33 findings in `.github/workflows/`, which Autopilot
protects from edits. Retain those rows and record the scope decision and outcome
for each. [Pinned edit-scope policy](https://github.com/velella-sh/offing/blob/b821f1ce170475aea318e7e72dc93a1c1af700ee/src/autopilot/limits/scope.ts)

The committed synthetic capture limits each run to four turns and 120 seconds
and uses the offline replay driver. Its provider cost is zero. The public
cohort evaluation requires an owner-approved budget for wall time, turns, tokens
and cost before the scheduled workflow can be enabled.
[Capture configuration](https://github.com/velella-sh/offing/blob/main/tests/autopilot-loop.test.ts)
· [Budget and scheduling status](https://github.com/velella-sh/offing/issues/965)

## Reproduce a planned attempt

Read the row's `commit`, `finding.id` and `wave` from the cohort. Use a
checkout at that full commit and build the Offing revision in `offingCommit`
with `npm ci` and `npm run build`. Use the recorded `ebbVersion` from that
checkout's lockfile.

From the built Offing checkout, preview the selected finding with a read-only
scan of local files.

```sh
OFFING_DATA_VERSION=bundled node dist/src/cli.js autopilot "$source_tree" \
  --dry-run --finding "$finding_id"
```

The preview uses the current date. To reproduce the historical wave, pass the
cohort's `scanDate` to the same scan and plan APIs. Run from the pinned Offing
checkout with the selected source tree and that row's finding ID.

```sh
OFFING_DATA_VERSION=bundled node --input-type=module - "$source_tree" "$finding_id" "$scan_date" <<'JS'
import { builtInDetectors } from "./dist/src/detectors/index.js";
import { scanRepository } from "./dist/src/engine/index.js";
import { buildPlan } from "./dist/src/plan-build.js";

const [root, findingId, date] = process.argv.slice(2);
const scan = await scanRepository(root, builtInDetectors, {
  noCache: true,
  scannedAt: new Date(date).toISOString(),
});
const selected = buildPlan(scan).items.find((item) => item.findingId === findingId);
if (!selected) throw new Error(`The frozen scan did not find ${findingId}`);
console.log(selected.wave);
JS
```

For a complete offline example, recalculate the committed
[raw fixture run and proof records](https://github.com/velella-sh/offing/blob/main/tests/fixtures/autopilot-evals/recorded/results.json)
from a built checkout.

```sh
npm run autopilot-evals:report -- --fixture tests/fixtures/autopilot-evals/recorded/results.json
```

The report divides each outcome count by all rows, including exclusions.
Medians for turns, elapsed time and provider cost use attempted rows with a
measurement for that field. The report retains the sample size for each
median and checks the SHA-256 digest of every non-green row's failure receipt.
The [capture commands](https://github.com/velella-sh/offing/tree/main/benchmarks/autopilot-evals#recorded-replay-scoreboard)
rerun the synthetic cases with local Docker and networking disabled inside the
test containers.

## Known biases

- A historical green run and a single Linux command favor projects with healthy
  CI and test setups the runner can detect. They give no baseline for other
  operating systems.
- A reviewed lifecycle finding with migration guidance favors supported
  ecosystems and well-understood migrations. The cohort's estimates apply to
  those selected attempts.
- Synthetic replays use pre-recorded edits and no provider calls. They check
  state transitions, budgets, receipts and aggregation. Timing and cost reflect
  the offline replay environment.
