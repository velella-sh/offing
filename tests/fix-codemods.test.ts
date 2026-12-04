import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, test } from "node:test";
import { validateRegistryV2 } from "@velella/ebb/registry";
import { getActiveData } from "../src/ebb-data.js";

import { builtInDetectors as detectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import { renameCodemodsFixer } from "../src/fix/codemods/index.js";
import { createMigrationPacket } from "../src/migration-packet.js";

const fixtures = resolve("tests/fixtures/codemods/codemods/syntax");
const temporaryRoots: string[] = [];
const manifest = JSON.stringify({
  name: "app",
  dependencies: {
    boom: "^3.2.2",
    request: "^2.88.2",
    cryptiles: "^4.1.3",
    sntp: "^3.0.2",
    "koa-router": "^7.4.0",
    "sourcemap-codec": "^1.4.8",
  },
});

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

async function repository(source: string): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-fix-codemods-"));
  temporaryRoots.push(root);
  await writeFile(join(root, "package.json"), manifest);
  await writeFile(join(root, "index.js"), source);
  return root;
}

test("acc-replacements: each codemod rewrites its import to the successor and the output matches the after fixture", async () => {
  const before = await readFile(join(fixtures, "before", "index.js"), "utf8");
  const after = await readFile(join(fixtures, "after", "index.js"), "utf8");
  const root = await repository(before);
  const patches = await renameCodemodsFixer.plan(await scanRepository(root, detectors));

  assert.equal(patches.length, 1);
  assert.equal(patches[0]!.path, "index.js");
  const hunk = patches[0]!.diff.split("\n").slice(2);
  const start = Number(/^@@ -(\d+)/.exec(hunk[0]!)![1]) - 1;
  const rebuilt = hunk
    .slice(1)
    .filter((line) => !line.startsWith("-"))
    .map((line) => line.slice(1));
  assert.deepEqual(rebuilt, after.split("\n").slice(start, start + rebuilt.length));
  assert.ok(rebuilt.includes('import type { Config } from "koa-router/types";'));
  assert.ok(rebuilt.includes('const notes = "boom is a word";'));
  assert.equal(await readFile(join(root, "index.js"), "utf8"), before);
});

test("acc-replacements: edits only observed compatible imports and lists incompatible call sites", async () => {
  const source =
    'const note = "boom"; const b = require("boom"); const c = require("cryptiles");\n' +
    'const request = require("request");\nrequest.get("/");\n';
  const root = await repository(source);
  const result = await scanRepository(root, detectors);
  const [patch] = await renameCodemodsFixer.plan(result);
  assert.match(
    patch?.diff ?? "",
    /const note = "boom"; const b = require\("@hapi\/boom"\); const c = require\("@hapi\/cryptiles"\);/,
  );
  assert.doesNotMatch(patch?.diff ?? "", /^[+-]const request/m);
  const finding = result.findings.find(({ ruleId }) => ruleId === "npm.package.request.deprecated");
  assert.ok(finding);
  const packet = createMigrationPacket(result, finding.id);
  assert.deepEqual(
    packet.usages.filter(({ kind }) => kind === "call").map(({ symbol, location }) => [symbol, location.line]),
    [["request.get", 3]],
  );
});

test("the planned patch is idempotent: scanning the fixed file plans nothing", async () => {
  const root = await repository(await readFile(join(fixtures, "after", "index.js"), "utf8"));
  assert.deepEqual(await renameCodemodsFixer.plan(await scanRepository(root, detectors)), []);
});

test("a package that is declared but never imported is left alone", async () => {
  const root = await repository("console.log('nothing to see');\n");
  assert.deepEqual(await renameCodemodsFixer.plan(await scanRepository(root, detectors)), []);
});

test("refuses if the active Ebb rules change or omit the reviewed successor", async (t) => {
  const result = await scanRepository(await repository('require("boom"); require("cryptiles");\n'), detectors);
  const data = await getActiveData();
  const read = data.readSync.bind(data);
  const registry = validateRegistryV2(structuredClone(read("registry/npm.json")));
  const boom = registry.rules.find(({ id }) => id === "npm.package.boom.deprecated");
  const cryptiles = registry.rules.find(({ id }) => id === "npm.package.cryptiles.deprecated");
  assert.ok(boom && cryptiles);
  boom.replacements = [{ purl: "pkg:npm/other", kind: "successor", name: "other" }];
  delete cryptiles.replacements;
  t.mock.method(data, "readSync", (path: string) => (path === "registry/npm.json" ? registry : read(path)));

  const refusals: string[] = [];
  assert.deepEqual(await renameCodemodsFixer.plan(result, (_, reason) => refusals.push(reason)), []);
  assert.equal(refusals.filter((reason) => reason.includes("reviewed import-compatible successor")).length, 2);
});

test("refuses subpaths and stale import locations without changing the source", async () => {
  const root = await repository('require("koa-router");\nrequire("boom");\n');
  await writeFile(join(root, "gone.js"), 'require("sourcemap-codec");\n');
  const result = await scanRepository(root, detectors);
  await rm(join(root, "gone.js"));
  const revised = 'require("koa-router/types");\nconst boom = "boom";\n';
  await writeFile(join(root, "index.js"), revised);
  const refusals: string[] = [];
  assert.deepEqual(await renameCodemodsFixer.plan(result, (_, reason) => refusals.push(reason)), []);
  assert.ok(refusals.some((reason) => reason.includes("subpath")));
  assert.ok(refusals.some((reason) => reason.includes("did not match")));
  assert.ok(refusals.some((reason) => reason.includes("could not be read")));
  assert.equal(await readFile(join(root, "index.js"), "utf8"), revised);
});
