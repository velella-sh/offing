import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { verificationJobs } from "../src/migration-evidence-review/config.js";
import { reviewMigrationEvidence } from "../src/migration-evidence-review/review.js";
import { actionOccurrences } from "../src/upgrade-completeness/actions.js";
import { renderUpgradeReview } from "../src/upgrade-completeness/render.js";
import { reviewUpgrades } from "../src/upgrade-completeness/review.js";

test("only associates changed validation with selected, updated jobs", async () => {
  const path = ".github/workflows/ci.yml";
  const [before, after] = await Promise.all(
    ["before", "after"].map(async (name) => ({
      path,
      contents: await readFile("tests/fixtures/migration-evidence-review/" + name + ".yml", "utf8"),
    })),
  );
  assert.ok(before && after);
  const jobs = verificationJobs(before);
  const heads = verificationJobs(after);
  const groups = reviewUpgrades(actionOccurrences(before), actionOccurrences(after));
  const sha = "1".repeat(40);
  const [review] = reviewMigrationEvidence(jobs, heads, groups, sha);
  assert.ok(review);
  assert.deepEqual(
    review.configuration.map(({ reason, job }) => [reason, job]),
    [
      ["validation-advisory", "verify"],
      ["validation-removed", "verify"],
    ],
  );
  assert.deepEqual(review.runs, [
    { path, job: "verify", evidence: { status: "unknown", reason: "configuration-only" } },
  ]);
  assert.deepEqual(review.proof, { status: "unknown", reason: "proof-unavailable" });
  assert.deepEqual(reviewMigrationEvidence(jobs, heads, [], sha), []);
  const proof = { upgrade: review.upgrade, sha, id: "a".repeat(64), verdict: "failed" as const };
  assert.deepEqual(reviewMigrationEvidence(jobs, heads, groups, sha, undefined, [proof])[0]?.proof, {
    status: "verified",
    id: proof.id,
    verdict: "failed",
  });
  assert.deepEqual(reviewMigrationEvidence(jobs, heads, groups, sha, undefined, [proof, proof])[0]?.proof, {
    status: "unknown",
    reason: "ambiguous-proof",
  });
});

test("the text review renders a verified proof verdict independently of CI run evidence", () => {
  const sha = "1".repeat(40);
  const proofId = "a".repeat(64);
  const rendered = renderUpgradeReview({
    schemaVersion: "offing.upgrade-review.v1",
    base: sha,
    head: sha,
    groups: [],
    unmatched: [],
    lockfile: { base: "missing", head: "missing", changes: [] },
    consistency: [],
    verification: {
      base: sha,
      head: sha,
      support: [],
      migration: [
        {
          upgrade: { ecosystem: "node", identity: "node", workspace: ".", basis: "effective", from: "20", to: "22" },
          configuration: [],
          runs: [],
          proof: { status: "verified", id: proofId, verdict: "failed" },
        },
      ],
    },
  });
  assert.ok(rendered.includes(proofId + " · failed"));
});
