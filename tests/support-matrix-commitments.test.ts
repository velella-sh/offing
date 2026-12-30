import assert from "node:assert/strict";
import { mkdir, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

import {
  commitmentState,
  constraintAccepts,
  readCommitments,
  supportConstraints,
} from "../src/support-matrix-verification/commitments.js";
import { runtimeOccurrences } from "../src/upgrade-completeness/providers/runtimes.js";
import { fixtureRoot } from "./upgrade-completeness-fixture.js";

test("workspace constraints and explicit commitments retain distinct provenance", async (t) => {
  const root = await fixtureRoot(t);
  await mkdir(join(root, "packages/web"), { recursive: true });
  await mkdir(join(root, ".offing"));
  await writeFile(join(root, "package.json"), '{"workspaces":["packages/*"],"engines":{"node":">=22"}}\n');
  await writeFile(join(root, "packages/web/package.json"), '{"engines":{"node":">=20 <24"}}\n');
  await writeFile(join(root, "pyproject.toml"), '[project]\nrequires-python = ">=3.10,<3.13"\n');
  await writeFile(
    join(root, ".offing/support-matrix.yml"),
    'version: 1\nworkspaces:\n  ".":\n    node: ["20", "22"]\n  packages/web:\n    node: ["20", "latest"]\n  ../escape:\n    node: ["20"]\n',
  );
  const constraints = supportConstraints(await runtimeOccurrences(root, []));
  assert.deepEqual(
    constraints.map(({ workspace, value, runtime }) => [workspace, value, runtime]),
    [
      [".", ">=22", "node"],
      ["packages/web", ">=20 <24", "node"],
      [".", ">=3.10,<3.13", "python"],
    ],
  );
  const declarations = await readCommitments(root);
  assert.deepEqual(
    declarations.map(({ workspace, value }) => [workspace, value]),
    [
      [".", "20"],
      [".", "22"],
      ["packages/web", "20"],
    ],
  );
  assert.ok(declarations.every(({ path, line }) => path === ".offing/support-matrix.yml" && line >= 4));
  const rootNode = constraints.filter(({ workspace, runtime }) => workspace === "." && runtime === "node");
  assert.equal(commitmentState(rootNode, "22"), "allowed-by-manifest");
  assert.equal(commitmentState(rootNode, "20"), "undeclared");
  assert.equal(
    commitmentState([...rootNode, ...declarations.filter(({ workspace }) => workspace === ".")], "20"),
    "conflicting",
  );
  assert.equal(
    commitmentState([...rootNode, ...declarations.filter(({ workspace }) => workspace === ".")], "22"),
    "committed",
  );
  const python = constraints.find(({ runtime }) => runtime === "python");
  assert.ok(python);
  assert.equal(constraintAccepts(python, "3.11"), true);
  assert.equal(constraintAccepts(python, "3.13"), false);
  assert.equal(constraintAccepts({ ...python, runtime: "node", value: "invalid" }, "20"), undefined);
});

test("rejects malformed or symlinked support policy", async (t) => {
  const root = await fixtureRoot(t);
  assert.deepEqual(await readCommitments(root), []);
  await mkdir(join(root, ".offing"));
  const file = join(root, "policy.yml");
  await writeFile(file, 'version: 1\nworkspaces: {".": {node: ["22"]}}\n');
  await symlink(file, join(root, ".offing/support-matrix.yml"));
  assert.deepEqual(await readCommitments(root), []);
});
