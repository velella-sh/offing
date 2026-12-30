import assert from "node:assert/strict";
import { test } from "node:test";

import { reviewMergeResult } from "../src/merge-result-review/review.js";
import type { UpgradeOccurrence } from "../src/upgrade-completeness/scope.js";

const make = (index: number, ref: string): UpgradeOccurrence => ({
  identity: "actions/setup-node",
  ecosystem: "actions",
  workspace: ".",
  slot: String(index),
  source: "workflow",
  location: { path: `${index}.yml`, line: 7 },
  declared: ref,
});

test("ninth occurrence added on destination counts once and merge queues have group attribution", async () => {
  const base = Array.from({ length: 8 }, (_, n) => make(n, "v4"));
  const head = base.map((entry) => ({ ...entry, declared: "v5" }));
  const ninth = make(9, "v4");
  const snapshots = new Map([
    ["base", base],
    ["head", head],
    ["destination", [...base, ninth]],
    ["result", [...head, ninth]],
  ]);
  const read = async (sha: string) => snapshots.get(sha) ?? [];
  const common = { destination: "destination", result: "result" };
  const reviewed = await reviewMergeResult(
    {
      status: "verified",
      refs: {
        ...common,
        kind: "pull-request",
        source: { base: "base", head: "head" },
        fork: true,
      },
    },
    read,
  );
  assert.equal(reviewed.status, "reviewed");
  if (reviewed.status !== "reviewed") return;
  assert.deepEqual(reviewed.destinationOnly, [ninth]);
  assert.deepEqual(
    reviewed.groups.map(({ updated, total }) => [updated, total]),
    [[8, 9]],
  );
  const group = await reviewMergeResult({ status: "verified", refs: { ...common, kind: "merge-group" } }, read);
  assert.equal(group.status === "reviewed" && group.attribution, "group");
  const unknown = { status: "unknown", reason: "missing-result" } as const;
  assert.deepEqual(await reviewMergeResult(unknown, read), unknown);
});
