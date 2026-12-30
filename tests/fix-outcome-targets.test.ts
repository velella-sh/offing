import assert from "node:assert/strict";
import { test } from "node:test";

import { compareTargetOutcomes } from "../src/fix-outcome-verification/outcomes.js";
import { recordFixTargets } from "../src/fix-outcome-verification/targets.js";
import { finding, path, plan } from "./fix-outcome-fixture.js";

test("records changed finding lines before patching and follows moved evidence", () => {
  const prior = [finding("target", 7), finding("unrelated", 9)];
  const manifest = recordFixTargets(prior, plan);
  assert.equal(manifest.length, 1);
  assert.equal(manifest[0]?.path, path);
  assert.equal(manifest[0]?.anchor, "- uses: actions/checkout@v4");
  assert.equal(manifest[0]?.reason, "planned-edit");
  assert.ok(Object.isFrozen(manifest) && Object.isFrozen(manifest[0]));
  assert.deepEqual(compareTargetOutcomes(manifest, prior, [finding("target", 12), finding("unrelated", 14)]), {
    resolved: 0,
    remaining: 1,
    unknown: 0,
    introduced: 0,
    unrelated: 1,
  });
  assert.deepEqual(recordFixTargets([finding("unrelated", 8)], plan), []);
  const otherRuleOnSameLine = { ...finding("other", 7), ruleId: "node.buffer.test" };
  assert.deepEqual(recordFixTargets([otherRuleOnSameLine], plan), []);
});

test("handles duplicated identities and explicit refusals conservatively", () => {
  const prior = [finding("duplicate", 7), finding("duplicate", 8)];
  const manifest = recordFixTargets(prior, plan);
  assert.equal(manifest[0]?.ambiguous, true);
  assert.equal(compareTargetOutcomes(manifest, prior, [finding("duplicate", 8)]).unknown, 1);
  assert.equal(compareTargetOutcomes(manifest, prior, []).resolved, 1);
  assert.deepEqual(
    recordFixTargets(prior, {
      ...plan,
      refusals: [{ findingId: "duplicate-7", fixer: "github-actions.uses", path, ruleId: "duplicate", reason: "held" }],
    }),
    [],
  );
});
