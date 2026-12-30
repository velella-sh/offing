import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import { parseActionsLockfile } from "../src/actions-lockfile/reader.js";

const officialPin = "actions/checkout@v4.2.2";
const officialCommit = "11bd71901bbe5b1630ceea73d27597364c9af683";

test("parses the v0.5.1 generator fixture with exact commit and enrollment location", async () => {
  const text = await readFile("tests/fixtures/actions-lockfile/official/actions.lock.fixture", "utf8");
  const report = parseActionsLockfile(text);
  assert.equal(report.status, "parsed");
  if (report.status !== "parsed") return;
  assert.deepEqual([...report.workflows.keys()], [".github/workflows/ci.yml"]);
  assert.deepEqual(report.dependencies.get(officialPin), {
    ref: "v4.2.2",
    commit: officialCommit,
    ownerId: 44036562,
    repoId: 197814629,
    uses: [],
    line: 11,
  });
  assert.equal(parseActionsLockfile(text.replace(officialCommit, "invalid")).status, "invalid");
  assert.equal(parseActionsLockfile(text.replace("v0.0.3", "v9")).status, "unsupported");
  assert.equal(parseActionsLockfile(text + "\nversion: v0.0.3\n").status, "invalid");
  assert.equal(parseActionsLockfile(text.replace("repo_id: 197814629", "repo_id: 0")).status, "invalid");
  assert.equal(parseActionsLockfile("").status, "invalid");
  assert.equal(parseActionsLockfile("version: v0.0.3").status, "parsed");
  assert.equal(parseActionsLockfile(undefined).status, "missing");
});
