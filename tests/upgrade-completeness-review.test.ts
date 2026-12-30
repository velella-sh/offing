import assert from "node:assert/strict";
import { test } from "node:test";

import { reviewUpgrades, unmatchedEvidence } from "../src/upgrade-completeness/review.js";
import type { UpgradeOccurrence } from "../src/upgrade-completeness/scope.js";

const occurrence = (index: number, declared: string): UpgradeOccurrence => ({
  ecosystem: "actions",
  identity: "actions/setup-node",
  workspace: ".",
  slot: String(index),
  declared,
  source: "workflow",
  location: { path: `workflow-${index}.yml`, line: 5 },
});

test("coverage counts 8/9 then 9/9, excluding removed refs, explicit exceptions and unrelated debt", () => {
  const eight = Array.from({ length: 8 }, (_, index) => occurrence(index, "v5"));
  const old = occurrence(8, "v4");
  const oldException = { ...occurrence(9, "v4"), exception: "explicit-exception" as const };
  const unrelated = occurrence(10, "v2");
  const before = [
    ...eight.map((item) => ({ ...item, declared: "v4" })),
    old,
    oldException,
    unrelated,
    occurrence(11, "v4"),
  ];
  const partial = [...eight, old, oldException, unrelated];
  const first = reviewUpgrades(before, partial)[0];
  assert.deepEqual([first?.updated, first?.remaining, first?.unresolved, first?.total], [8, 1, 0, 9]);
  const complete = reviewUpgrades(before, [...eight, { ...old, declared: "v5" }, unrelated])[0];
  assert.deepEqual([complete?.updated, complete?.remaining, complete?.total], [9, 0, 9]);
  assert.deepEqual(reviewUpgrades([...before].reverse(), [...partial].reverse()), reviewUpgrades(before, partial));
});

test("ambiguous matches and unresolved results are reviewable with or without a group", () => {
  const a = occurrence(0, "v3");
  const b = occurrence(1, "v3");
  const c = { ...occurrence(2, "${{ inputs.ref }}"), unresolved: "expression" as const };
  const head = [occurrence(0, "v4"), occurrence(1, "v4"), occurrence(1, "v5"), c];
  const group = reviewUpgrades([a, b], head)[0];
  assert.equal(group?.unresolved, 3);
  assert.deepEqual(
    group?.evidence.map(({ decision }) => decision.reason),
    ["matched-upgrade", "ambiguous-match", "ambiguous-match", "expression"],
  );
  assert.deepEqual(
    unmatchedEvidence([b], head.slice(1), []).map(({ decision }) => decision.reason),
    ["ambiguous-match", "ambiguous-match", "expression"],
  );
});
