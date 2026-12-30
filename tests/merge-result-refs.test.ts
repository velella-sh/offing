import assert from "node:assert/strict";
import { test } from "node:test";

import { mergeEventRefs } from "../src/merge-result-review/refs.js";

const original = "1".repeat(40);
const current = "2".repeat(40);
const head = "3".repeat(40);
const result = "4".repeat(40);
const payload = {
  pull_request: {
    base: { sha: current, repo: { full_name: "test/base" } },
    head: { sha: head, repo: { full_name: "test/fork" } },
  },
};

test("PR and merge group payloads keep all immutable SHA roles distinct", () => {
  assert.deepEqual(mergeEventRefs("pull_request", payload, { comparisonBase: original, result }), {
    kind: "pull-request",
    source: { base: original, head },
    destination: current,
    result,
    fork: true,
  });
  assert.deepEqual(mergeEventRefs("merge_group", { merge_group: { base_sha: current, head_sha: result } }), {
    kind: "merge-group",
    destination: current,
    result,
  });
  assert.deepEqual(mergeEventRefs("pull_request", payload), { kind: "unknown", reason: "missing-comparison-base" });
  assert.deepEqual(mergeEventRefs("pull_request_target", payload, { comparisonBase: original }), {
    kind: "unknown",
    reason: "missing-result",
  });
  assert.deepEqual(mergeEventRefs("merge_group", {}), { kind: "unknown", reason: "invalid-ref" });
});
