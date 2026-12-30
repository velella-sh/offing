import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import { verificationJobs } from "../src/migration-evidence-review/config.js";
import { readCoverage } from "../src/support-matrix-verification/coverage.js";

test("keeps literal PR and scheduled rows, matrix exclusions, runtime expressions, and run evidence distinct", async () => {
  const [pr, scheduled] = await Promise.all(
    ["ci", "scheduled"].map(async (name) => ({
      path: ".github/workflows/" + name + ".yml",
      contents: await readFile("tests/fixtures/support-matrix-verification/" + name + ".yml", "utf8"),
    })),
  );
  assert.ok(pr && scheduled);
  const external = {
    path: ".github/workflows/shared.yml",
    contents: "on: pull_request\njobs:\n  shared:\n    uses: other/repo/.github/workflows/test.yml@v1\n",
  };
  const expression = {
    ...scheduled,
    path: ".github/workflows/dynamic.yml",
    contents: scheduled.contents.replace("node-version: 20", "node-version: \${{ inputs.version }}"),
  };
  const included = {
    ...pr,
    contents: pr.contents.replace("        exclude:", "        include:\n          - node: 28\n        exclude:"),
  };
  const workflows = [included, scheduled, external, expression];
  const jobs = workflows.flatMap(verificationJobs);
  const sha = "1".repeat(40);
  const report = readCoverage(workflows, jobs, sha, {
    origin: "github-actions",
    runs: [
      {
        sha,
        path: pr.path,
        job: "test",
        trigger: "pull_request",
        combination: "node=22",
        id: "19",
        started: true,
        conclusion: "success",
      },
    ],
  });
  assert.deepEqual(
    report.rows.map(({ version, trigger }) => [version, trigger]),
    [
      ["20", "pull_request"],
      ["22", "pull_request"],
      ["24", "pull_request"],
      ["28", "pull_request"],
      ["20", "schedule"],
    ],
  );
  assert.deepEqual(report.rows[1]?.run, {
    status: "observed",
    id: "19",
    started: true,
    successful: true,
    conclusion: "success",
  });
  assert.deepEqual(report.rows[0]?.run, { status: "unknown", reason: "run-not-found" });
  assert.deepEqual(
    report.unknown.map(({ reason }) => reason),
    ["reusable-workflow", "unresolved-matrix-or-version"],
  );
  assert.ok(report.rows.every(({ configuration }) => configuration === "configured"));
  const filtered = {
    ...pr,
    contents: pr.contents.replace("on: pull_request", "on:\n  pull_request:\n    paths: ['src/**']"),
  };
  assert.ok(
    readCoverage([filtered], verificationJobs(filtered), sha).rows.every(
      ({ configuration }) => configuration === "conditional",
    ),
  );
});
