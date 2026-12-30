import assert from "node:assert/strict";
import { test } from "node:test";

import { observeRun } from "../src/migration-evidence-review/runs.js";

const target = { sha: "1".repeat(40), path: ".github/workflows/test.yml", job: "test", trigger: "pull_request" };
const success = { ...target, id: "19", conclusion: "success" as const, started: true };

test("requires trusted, unambiguous records with the same commit, trigger, workflow and job", () => {
  assert.deepEqual(observeRun(target), { status: "unknown", reason: "configuration-only" });
  assert.deepEqual(observeRun(target, { origin: "unavailable", reason: "fork-evidence-unavailable" }), {
    status: "unknown",
    reason: "fork-evidence-unavailable",
  });
  for (const record of [
    { ...success, sha: "2".repeat(40) },
    { ...success, sha: "0".repeat(40) },
    { ...success, trigger: "schedule" },
    { ...success, job: "other" },
    { ...success, path: ".github/workflows/other.yml" },
    { ...success, combination: "node=22" },
    { ...success, id: "" },
  ])
    assert.deepEqual(observeRun(target, { origin: "github-actions", runs: [record] }), {
      status: "unknown",
      reason: "run-not-found",
    });
  assert.deepEqual(observeRun(target, { origin: "github-actions", runs: [success, { ...success, id: "20" }] }), {
    status: "unknown",
    reason: "ambiguous-run",
  });
});

test("observed job start and successful completion are independent and skipped is never started", () => {
  for (const conclusion of ["success", "failure", "cancelled", "skipped", "in-progress"] as const) {
    const run = { ...success, conclusion };
    assert.deepEqual(observeRun(target, { origin: "github-actions", runs: [run] }), {
      status: "observed",
      id: "19",
      conclusion,
      started: conclusion !== "skipped",
      successful: conclusion === "success",
    });
  }
  assert.deepEqual(observeRun(target, { origin: "github-actions", runs: [{ ...success, started: false }] }), {
    status: "observed",
    id: "19",
    conclusion: "success",
    started: false,
    successful: false,
  });
});
