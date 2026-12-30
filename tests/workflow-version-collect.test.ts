import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

import { workflowSnapshot } from "../src/upgrade-completeness/actions.js";
import { collectWorkflowRefs } from "../src/workflow-version-consistency/collect.js";
import { fixtureRoot } from "./upgrade-completeness-fixture.js";

test("collects a composite once with a cycle, preserves subpaths, and leaves remote calls declared", async (t) => {
  const root = await fixtureRoot(t);
  await mkdir(join(root, ".github/actions/check"), { recursive: true });
  await writeFile(
    join(root, ".github/actions/check/action.yml"),
    `runs:
  using: composite
  steps:
    - uses: owner/repo/check@v1
    - uses: owner/repo/Check@v1
    - uses: $/.github/actions/check
`,
  );
  await writeFile(
    join(root, ".github/workflows/ci.yml"),
    `jobs:
  verify:
    steps:
      - uses: $/.github/actions/check
      - uses: $/.github/actions/check
  remote:
    uses: owner/repo/.github/workflows/shared.yml@v1
`,
  );
  const result = collectWorkflowRefs(await workflowSnapshot(root), { status: "missing" });
  assert.deepEqual(
    result.map((entry) => [entry.identity, entry.source, entry.effective]),
    [
      ["owner/repo/.github/workflows/shared.yml", "workflow", undefined],
      ["owner/repo/check", "composite", undefined],
      ["owner/repo/Check", "composite", undefined],
    ],
  );
  assert.equal(result[1]?.via?.[0], ".github/workflows/ci.yml");
});
