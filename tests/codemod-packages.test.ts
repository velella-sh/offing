import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { after, test, type TestContext } from "node:test";
import { promisify } from "node:util";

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
  const nodeSassDep = npm.rules.find(({ id }) => id === "npm.package.node-sass.deprecated");
  const nodeSassEol = npm.rules.find(({ id }) => id === "npm.package.node-sass.eol");
  const sklearn = python.rules.find(({ id }) => id === "python.package.sklearn.deprecated");
  const pep8 = python.rules.find(({ id }) => id === "python.package.pep8.deprecated");
  const distribute = python.rules.find(({ id }) => id === "python.package.distribute.deprecated");
  const imagej = python.rules.find(({ id }) => id === "python.package.imagej.deprecated");
  const agentops = python.rules.find(({ id }) => id === "python.package.agentops-toolkit.eol");
  assert.ok(boom?.replacements?.[0] && sklearn?.replacements?.[0]);
  boom.replacements[0].vers = npmVers;
  if (nodeSassDep?.replacements?.[0]) nodeSassDep.replacements[0].vers = npmVers;
  if (nodeSassEol?.replacements?.[0]) nodeSassEol.replacements[0].vers = npmVers;
  sklearn.replacements[0].vers = pythonVers;
  if (pep8?.replacements?.[0]) pep8.replacements[0].vers = pythonVers;
  if (distribute?.replacements?.[0]) distribute.replacements[0].vers = pythonVers;
  if (imagej?.replacements?.[0]) imagej.replacements[0].vers = pythonVers;
  if (agentops?.replacements?.[0]) agentops.replacements[0].vers = pythonVers;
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

test("acc-replacements: unrepresentable versions, unsafe successors and unresolved locks leave manifests unchanged", async (t) => {
  const released = await repository({ "package.json": '{"dependencies":{"boom":"^3.2.2","natives":"^1.0.0"}}\n' });
  const unsupported = await fix(released);
  assert.deepEqual(unsupported.patches, []);
  assert.ok(
    unsupported.refusals.some(({ reason }) =>
      /successor version range cannot be represented in the existing npm version style/.test(reason),
    ),
  );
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

const exec = promisify(execFile);

test("acc-replacements: registered npm and PyPI codemods rewrite imports and deduplicate overlapping rules", async (t) => {
  await withSyntheticRanges(t);
  const root = await repository({
    "package.json": `${JSON.stringify({
      name: "sample",
      dependencies: {
        "babel-eslint": "^10.1.0",
        "node-sass": "^9.0.0",
        "rollup-plugin-terser": "^7.0.2",
        "rollup-plugin-babel": "^4.4.0",
        "i18next-parser": "^5.0.0",
        "@hapi/joi": "^17.1.1",
        jade: "^1.11.0",
        "node-pre-gyp": "^0.17.0",
        "@humanwhocodes/config-array": "^0.13.0",
        "@humanwhocodes/object-schema": "^2.0.3",
      },
    })}\n`,
    "app.js": `${[
      'const parser = require("babel-eslint");',
      'const sass = require("node-sass");',
      'import terser from "rollup-plugin-terser";',
      'import babel from "rollup-plugin-babel";',
      'import { transform } from "i18next-parser";',
      'const Joi = require("@hapi/joi");',
      'const jade = require("jade");',
      'const preGyp = require("node-pre-gyp");',
      'import { ConfigArray } from "@humanwhocodes/config-array";',
      'import { ObjectSchema } from "@humanwhocodes/object-schema";',
    ].join("\n")}\n`,
    "requirements.txt": "pep8==1.7.1\ndistribute==0.7.3\nimagej==1.0.0\nagentops-toolkit==0.1.0\n",
    "check.py": "import pep8\nimport pep8 as p\nfrom pep8 import StyleGuide\nimport imagej\n",
  });
  const plan = await fix(root);
  assert.deepEqual(
    plan.patches.map(({ path }) => path),
    ["app.js", "check.py", "package.json", "requirements.txt"],
  );
  await applyPatches(root, plan.patches);
  const app = await readFile(join(root, "app.js"), "utf8");
  for (const successor of [
    "@babel/eslint-parser",
    "sass",
    "@rollup/plugin-terser",
    "@rollup/plugin-babel",
    "i18next-cli",
    "joi",
    "pug",
    "@mapbox/node-pre-gyp",
    "@eslint/config-array",
    "@eslint/object-schema",
  ]) {
    assert.ok(app.includes(`"${successor}"`), `expected ${successor} in app.js`);
  }
  assert.equal(
    await readFile(join(root, "check.py"), "utf8"),
    "import pycodestyle as pep8\nimport pycodestyle as p\nfrom pycodestyle import StyleGuide\nimport imagej\n",
  );
  const reqs = await readFile(join(root, "requirements.txt"), "utf8");
  assert.equal(reqs, "pycodestyle==1.2.3\nsetuptools==1.2.3\npyimagej==1.2.3\nagentops-accelerator==1.2.3\n");
  assert.match(await readFile(join(root, "package.json"), "utf8"), /"sass":"\^10\.0\.0"/);
});

test("acc-replacements: offing fix --dry-run prints the replacement diff without modifying files", async () => {
  const before = 'const Boom = require("boom");\n';
  const manifestBefore = '{"name":"sample","dependencies":{"boom":"^3.2.2"}}\n';
  const root = await repository({ "package.json": manifestBefore, "index.js": before });
  const cli = resolve("dist/src/cli.js");
  const { stdout, stderr } = await exec(process.execPath, [cli, "fix", root, "--dry-run", "--data-version", "bundled"]);
  assert.match(stdout, /^--- a\/index\.js/m);
  assert.match(stdout, /^\-const Boom = require\("boom"\);/m);
  assert.match(stdout, /^\+const Boom = require\("@hapi\/boom"\);/m);
  assert.match(stderr, /1 patch printed; nothing was written/);
  assert.equal(await readFile(join(root, "index.js"), "utf8"), before);
  assert.equal(await readFile(join(root, "package.json"), "utf8"), manifestBefore);

  const { stdout: jsonOut } = await exec(process.execPath, [
    cli,
    "fix",
    root,
    "--dry-run",
    "--json",
    "--data-version",
    "bundled",
  ]);
  const report = JSON.parse(jsonOut) as { patches: Array<{ path: string }>; refusals: Array<{ path: string }> };
  assert.deepEqual(
    report.patches.map(({ path }) => path),
    ["index.js"],
  );
  assert.ok(report.refusals.some(({ path }) => path === "package.json"));
});
