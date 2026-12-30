import assert from "node:assert/strict";
import { test } from "node:test";
import { requiredChecks } from "../src/required-check-readiness/rules.js";

test("keeps denied and absent rule facts unknown and applies only exact branch facts", () => {
  const facts = { branch: "main", checks: ["verify", "check", "verify"], queue: null, source: "host export" };
  assert.deepEqual(requiredChecks(facts, "main"), {
    status: "available",
    value: { ...facts, checks: ["check", "verify"] },
  });
  assert.deepEqual(requiredChecks(facts, "release"), { status: "unknown", reason: "different-branch" });
  assert.deepEqual(requiredChecks(undefined, "main"), { status: "unknown", reason: "absent" });
  assert.deepEqual(requiredChecks({ status: "access-denied" }, "main"), { status: "unknown", reason: "access-denied" });
  assert.deepEqual(requiredChecks({ ...facts, checks: [4] }, "main"), { status: "unknown", reason: "invalid" });
});
