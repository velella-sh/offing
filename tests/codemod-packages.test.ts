import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test, type TestContext } from "node:test";

import { validateRegistryV2 } from "@velella/ebb/registry";
import { builtInDetectors } from "../src/detectors/index.js";
import { getActiveData } from "../src/ebb-data.js";
import { scanRepository } from "../src/engine/index.js";
import { planFixReport } from "../src/fix/index.js";
import { applyPatches, cleanup, repository } from "./codemod-helpers.js";

after(cleanup);

/** Release data does not supply these ranges. Exercise the consumer path with synthetic active Ebb metadata. */
async function withSyntheticRanges(
  t: TestContext,
  pythonVers = "vers:pypi/1.2.3",
  npmVers = "vers:npm/^10.0.0",
): Promise<void> {
  const active = await getActiveData();
  const read = active.readSync.bind(active);
  const npm = validateRegistryV2(structuredClone(read("registry/npm.json")));
  const python = validateRegistryV2(structuredClone(read("registry/python.json")));
  const boom = npm.rules.find(({ id }) => id === "npm.package.boom.deprecated");
  const sklearn = python.rules.find(({ id }) => id === "python.package.sklearn.deprecated");
  assert.ok(boom?.replacements?.[0] && sklearn?.replacements?.[0]);
  boom.replacements[0].vers = npmVers;
  sklearn.replacements[0].vers = pythonVers;
  t.mock.method(active, "readSync", (path: string) => {
    if (path === "registry/npm.json") return npm;
    if (path === "registry/python.json") return python;
    return read(path);
  });
}

async function fix(root: string) {
  return planFixReport(await scanRepository(root, builtInDetectors, { noCache: true }));
}

const manifest = '{\n  "name": "sample",\n  "dependencies": {"boom" : "^3.2.2"}\n}\n';

test("acc-replacements: package manifests consume the active Ebb successor range and retain version style", async (t) => {
  await withSyntheticRanges(t);
  const cases: [string, string, RegExp][] = [
    ["package.json", manifest, /\+  "dependencies": \{"@hapi\/boom" : "\^10\.0\.0"\}/],
    [
      "requirements-dev.txt",
      "sklearn == 0.0 ; python_version >= '3.10'  # keep\n",
      /\+scikit-learn == 1\.2\.3 ; python_version >= '3\.10'  # keep/,
    ],
    [
      "pyproject.toml",
      "[project]\ndependencies = ['sklearn==0.0', 'other>=1']\n",
      /\+dependencies = \['scikit-learn==1\.2\.3', 'other>=1'\]/,
    ],
    ["pyproject.toml", "[tool.poetry.dependencies]\n'sklearn' = '0.0' # keep\n", /\+'scikit-learn' = '1\.2\.3' # keep/],
  ];
  for (const [path, before, expected] of cases) {
    const root = await repository({ [path]: before });
    const plan = await fix(root);
    assert.deepEqual(
      plan.patches.map((patch) => patch.path),
      [path],
    );
    assert.match(plan.patches[0]?.diff ?? "", expected);
    assert.equal(await readFile(join(root, path), "utf8"), before);
    await applyPatches(root, plan.patches);
    assert.deepEqual((await fix(root)).patches, []);
  }
});

test("acc-replacements: missing versions, unsafe successors and unresolved locks leave manifests unchanged", async (t) => {
  const released = await repository({ "package.json": '{"dependencies":{"boom":"^3.2.2","natives":"^1.0.0"}}\n' });
  const unsupported = await fix(released);
  assert.deepEqual(unsupported.patches, []);
  assert.ok(unsupported.refusals.some(({ reason }) => /does not name a successor version range/.test(reason)));
  assert.ok(unsupported.refusals.some(({ reason }) => /needs a manual migration/.test(reason)));

  await withSyntheticRanges(t);
  const locked = await repository({
    "package.json": '{"workspaces":["apps/*"]}\n',
    "apps/consumer/package.json": manifest,
    "pnpm-lock.yaml": "lockfileVersion: '9.0'\n",
    "pyproject.toml": "[project]\ndependencies = ['sklearn==0.0']\n",
    "uv.lock": "version = 1\n",
  });
  const lockedPlan = await fix(locked);
  assert.deepEqual(lockedPlan.patches, []);
  assert.ok(
    lockedPlan.refusals.some(
      ({ path, reason }) => path === "apps/consumer/package.json" && /pnpm-lock.yaml.*offline/.test(reason),
    ),
  );
  assert.ok(
    lockedPlan.refusals.some(({ path, reason }) => path === "pyproject.toml" && /uv.lock.*offline/.test(reason)),
  );
});

test("acc-replacements: range bounds and spacing survive the rewrite without resolving a release", async (t) => {
  await withSyntheticRanges(t, "vers:pypi/>=1.2|<2", "vers:npm/>=10.0.0|<11.0.0");
  const root = await repository({
    "package.json": manifest,
    "index.js": 'const thing = require("boom");\n',
    "requirements.txt": "# keep this line\r\nsklearn >= 0.1, < 1 ; python_version >= '3.10'\r\n",
  });
  const plan = await fix(root);
  assert.deepEqual(
    plan.patches.map(({ path }) => path),
    ["index.js", "package.json", "requirements.txt"],
  );
  await applyPatches(root, plan.patches);
  assert.match(await readFile(join(root, "package.json"), "utf8"), /"@hapi\/boom" : "\^10\.0\.0"/);
  assert.equal(await readFile(join(root, "index.js"), "utf8"), 'const thing = require("@hapi/boom");\n');
  assert.equal(
    await readFile(join(root, "requirements.txt"), "utf8"),
    "# keep this line\r\nscikit-learn >= 1.2, < 2 ; python_version >= '3.10'\r\n",
  );
});

test("acc-replacements: unsafe declaration shapes and collisions report a refusal", async (t) => {
  await withSyntheticRanges(t);
  const cases: [Record<string, string>, RegExp][] = [
    [
      { "package.json": '{"dependencies":{"boom":"^3.2.2","@hapi/boom":"^10.0.0"}}\n' },
      /successor is already declared/,
    ],
    [{ "package.json": '{"dependencies":{"boom":"3.2.2"}}\n' }, /existing npm version style/],
    [{ "package.json": manifest, "index.js": 'require("boom/subpath");\n' }, /needs a manual migration/],
    [{ "requirements.txt": "sklearn==0.0 --hash=sha256:x\n" }, /hashed dependencies/],
    [{ "requirements.txt": "sklearn[extra]==0.0\n" }, /existing Python version style/],
    [
      { "pyproject.toml": "[project]\ndependencies = ['sklearn==0.0', 'scikit-learn==1.2.3']\n" },
      /successor is already declared/,
    ],
  ];
  for (const [files, expected] of cases) {
    const plan = await fix(await repository(files));
    assert.deepEqual(plan.patches, []);
    assert.ok(plan.refusals.some(({ reason }) => expected.test(reason)));
  }
});
