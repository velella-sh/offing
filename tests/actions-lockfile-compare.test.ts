import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import { compareActionLocks } from "../src/actions-lockfile/compare.js";
import { parseActionsLockfile } from "../src/actions-lockfile/reader.js";
import { collectWorkflowRefs } from "../src/workflow-version-consistency/collect.js";

test("unchanged YAML detects one attributable lock-only update and distinguishes coverage changes", async () => {
  const lock = await readFile("tests/fixtures/actions-lockfile/official/actions.lock.fixture", "utf8");
  const contents = await readFile("tests/fixtures/actions-lockfile/official/ci.yml", "utf8");
  const files = [
    { path: ".github/workflows/ci.yml", contents },
    { path: ".github/workflows/uncovered.yml", contents },
  ];
  const base = collectWorkflowRefs(files, parseActionsLockfile(lock));
  const head = collectWorkflowRefs(
    files,
    parseActionsLockfile(lock.replace(/sha1-[a-f0-9]{40}/, "sha1-" + "2".repeat(40))),
  );
  const found = compareActionLocks(base, head, { base: "parsed", head: "parsed" });
  assert.deepEqual(
    found.map(({ kind, workflow, head }) => [kind, workflow, head?.effective]),
    [["commit-changed", ".github/workflows/ci.yml", "2".repeat(40)]],
  );
  const missing = collectWorkflowRefs(files, { status: "missing" });
  assert.equal(compareActionLocks(missing, head, { base: "missing", head: "parsed" })[0]?.kind, "coverage-added");
  assert.equal(compareActionLocks(head, missing, { base: "parsed", head: "missing" })[0]?.kind, "coverage-removed");
  assert.deepEqual(compareActionLocks(base, head, { base: "parsed", head: "invalid" }), []);
});

test("follows enrolled indirect lock edges without accepting unrelated or cyclic entries", () => {
  const pin = "owner/dep@v1";
  const path = ".github/workflows/ci.yml";
  const file = { path, contents: "jobs:\n  test:\n    steps:\n      - uses: owner/root@v1\n" };
  const make = (sha: string) =>
    collectWorkflowRefs(
      [file],
      parseActionsLockfile(`version: v0.0.3
workflows:
  ${path}: [owner/root@v1, ${pin}, owner/other@v1]
dependencies:
  owner/root@v1:
    ref: v1
    commit: sha1-${"1".repeat(40)}
    owner_id: 1
    repo_id: 1
    uses: [${pin}]
  ${pin}:
    ref: v1
    commit: sha1-${sha}
    owner_id: 1
    repo_id: 2
    uses: [owner/root@v1]
  owner/other@v1:
    ref: v1
    commit: sha1-${sha}
    owner_id: 1
    repo_id: 3
`),
    );
  const result = compareActionLocks(make("2".repeat(40)), make("3".repeat(40)), { base: "parsed", head: "parsed" });
  assert.deepEqual(
    result.map((fact) => [fact.pin, fact.head?.lock?.edge, fact.head?.via]),
    [[pin, "indirect", [path, "owner/root@v1"]]],
  );
});
