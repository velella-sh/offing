import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { runtimeOccurrences } from "../src/upgrade-completeness/providers/runtimes.js";
import { workflowRuntimeOccurrences } from "../src/upgrade-completeness/runtimes.js";
import { reviewUpgrades } from "../src/upgrade-completeness/review.js";

test("workspace manifests and CI correlate local literals while root debt and non-literal inputs stay distinct", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-runtime-review-"));
  t.after(() => rm(root, { force: true, recursive: true }));
  await mkdir(join(root, "apps/demo"), { recursive: true });
  await writeFile(join(root, "package.json"), '{"engines":{"node":"20"},"workspaces":["apps/*"]}');
  await writeFile(join(root, "pyproject.toml"), '[tool.uv.workspace]\nmembers = ["apps/*"]\n');
  await writeFile(join(root, "apps/demo/pyproject.toml"), '[project]\nrequires-python = ">=3.10"\n');
  const pin = join(root, "apps/demo/package.json");
  const workflow = (version: string) => [
    {
      path: ".github/workflows/ci.yml",
      contents: `jobs:
  build:
    defaults:
      run:
        working-directory: apps/demo
    steps:
      - uses: actions/setup-node@v5
        with:
          node-version: ${version}
      - id: unknown
        uses: actions/setup-node@v5
        with:
          node-version: \${{ inputs.version }}
`,
    },
  ];
  await writeFile(pin, '{"volta":{"node":"20"}}');
  const before = await runtimeOccurrences(root, workflow("20"));
  await writeFile(pin, '{"volta":{"node":"22"}}');
  const after = await runtimeOccurrences(root, workflow("20"));
  const [group] = reviewUpgrades(before, after);
  assert.deepEqual([group?.workspace, group?.updated, group?.remaining, group?.unresolved], ["apps/demo", 1, 1, 1]);
  assert.ok(
    after.some((entry) => entry.ecosystem === "python" && entry.location.line === 2 && entry.unresolved === "range"),
  );
});

test("a deliberate Python matrix stays outside the denominator", () => {
  const [first, second] = workflowRuntimeOccurrences(
    {
      path: ".github/workflows/ci.yml",
      contents: `jobs:
  build:
    strategy:
      matrix:
        version: ['3.10', '3.12']
    steps:
      - uses: actions/setup-python@v5
        with:
          python-version: \${{ matrix.version }}
`,
    },
    "python",
  );
  assert.deepEqual([first?.declared, second?.declared], ["3.10", "3.12"]);
  assert.equal(first?.exception, "mixed-versions");
  assert.equal(second?.location.line, 5);
});
