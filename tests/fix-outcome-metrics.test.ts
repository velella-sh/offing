import assert from "node:assert/strict";
import { test } from "node:test";
import { targetMetric } from "../benchmarks/fix-evals/target-outcomes.js";
import { compareFindings } from "../src/diff.js";
import { evidence, finding, plan } from "./fix-outcome-fixture.js";

test("the same input has one false file-wide result and one passing target result", () => {
  const before = evidence([finding("target", 7), finding("debt", 9)]);
  const after = evidence([finding("debt", 9)]);
  const { fixed } = compareFindings(before.findings, after.findings);
  assert.equal(
    before.findings.every((row) => fixed.includes(row)),
    false,
  );
  assert.deepEqual(targetMetric(before, after, plan), {
    resolved: 1,
    remaining: 0,
    unknown: 0,
    introduced: 0,
    unrelated: 1,
    scorable: true,
    resolvedAll: true,
  });
  assert.equal(targetMetric(before, after, { ...plan, patches: [] }).resolvedAll, null);
});
