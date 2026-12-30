import assert from "node:assert/strict";
import { test } from "node:test";

import { scopeDecision, type UpgradeGroup, type UpgradeOccurrence } from "../src/upgrade-completeness/scope.js";

const group: UpgradeGroup = {
  ecosystem: "actions",
  identity: "owner/repo/setup",
  workspace: ".",
  basis: "declared",
  from: "v1",
  to: "v2",
};
const original: UpgradeOccurrence = {
  ecosystem: "actions",
  identity: group.identity,
  workspace: ".",
  slot: "job/step",
  source: "workflow",
  location: { path: "ci.yml", line: 12 },
  declared: "v1",
};

test("scope uses the full action path and workspace", () => {
  for (const head of [
    { ...original, identity: "owner/repo/cleanup" },
    { ...original, workspace: "pkg" },
  ]) {
    assert.deepEqual(scopeDecision(group, original, head, false), { status: "excluded", reason: "different-scope" });
  }
  assert.deepEqual(scopeDecision(group, original, { ...original, declared: "v3" }, false), {
    status: "unresolved",
    reason: "different-target",
  });
  assert.deepEqual(scopeDecision(group, original, { ...original, exception: "mixed-versions" }, false), {
    status: "excluded",
    reason: "mixed-versions",
  });
  assert.deepEqual(
    scopeDecision({ ...group, basis: "effective" }, original, { ...original, effective: "pin" }, false),
    {
      status: "unresolved",
      reason: "missing-evidence",
    },
  );
});
