import assert from "node:assert/strict";
import { test } from "node:test";

import { workflowConsistencyEvidence } from "../src/workflow-version-consistency/evidence.js";
import { reviewUpgrades } from "../src/upgrade-completeness/review.js";
import type { UpgradeOccurrence } from "../src/upgrade-completeness/scope.js";

const make = (line: number): UpgradeOccurrence => ({
  ecosystem: "actions",
  identity: "actions/setup-node",
  workspace: ".",
  slot: String(line),
  location: { path: ".github/workflows/ci.yml", line },
  declared: "v4",
  source: "workflow",
});

test("locates one introduced divergent ref among twenty matching refs and permits an explicit exception", () => {
  const base = Array.from({ length: 21 }, (_, line) => make(line + 1));
  const outlier = { ...make(21), declared: "v5" };
  const head = [...base.slice(0, 20), outlier];
  assert.deepEqual(
    workflowConsistencyEvidence(base, head, reviewUpgrades(base, head)).map(({ kind, occurrence }) => [
      kind,
      occurrence.location.line,
    ]),
    [["introduced", 21]],
  );
  const exempt = [...head.slice(0, 20), { ...outlier, exception: "explicit-exception" as const }];
  assert.deepEqual(workflowConsistencyEvidence(base, exempt, reviewUpgrades(base, exempt)), []);
  assert.deepEqual(workflowConsistencyEvidence(head, head, []), []);
});
