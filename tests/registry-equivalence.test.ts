import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test, after } from "node:test";

import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import { BUNDLE_FILE, SIGNATURE_FILE, cachedBundleDirectory } from "@velella/ebb/data-source";
import { buildDataBundle, serializeDataBundle } from "ebb-legacy/data-bundle";
import { legacyRule } from "ebb-legacy/registry";
import { configureActiveData } from "../src/ebb-data.js";
import { legacyRegistry } from "./ebb-legacy-fixtures.js";

import { copyFixtureTree } from "./fixture-copies.js";

const fixtureRoots: string[] = [];
const equivalenceFixture = await copyFixtureTree(resolve("tests/fixtures/registry-equivalence"), fixtureRoots);
after(async () => {
  await Promise.all(fixtureRoots.map((root) => rm(root, { recursive: true, force: true })));
});

// Registries were migrated from v1 to v2 without changing what detectors see. These tests keep that true.

test("the historical v2 data reports the same findings as the v1 migration fixture", async (t) => {
  const root = equivalenceFixture;
  const cacheDirectory = await mkdtemp(join(tmpdir(), "offing-registry-equivalence-"));
  fixtureRoots.push(cacheDirectory);
  const bundle = await buildDataBundle({
    root: resolve("node_modules/ebb-legacy"),
    createdAt: "2026-11-11T00:00:00Z",
    minimumEbbVersion: "0.2.0",
  });
  const directory = cachedBundleDirectory(cacheDirectory, bundle.manifest.version);
  await mkdir(directory, { recursive: true });
  await writeFile(join(directory, BUNDLE_FILE), serializeDataBundle(bundle));
  await writeFile(join(directory, SIGNATURE_FILE), "{}");
  configureActiveData({
    cacheDirectory,
    pinnedVersion: bundle.manifest.version,
    verifySignature: () => ({ identity: "fixture", issuer: "fixture" }),
  });
  t.after(() => configureActiveData());
  const result = await scanRepository(root, builtInDetectors);
  // `data` and `coverage` describe the environment around the rules, not the findings the registries produce.
  const {
    root: _root,
    scannedAt: _scannedAt,
    unclassified: _unclassified,
    data: _data,
    coverage: _coverage,
    ...stable
  } = result;
  // Node.js runtime finding ids embed the scanned folder's absolute path, so compare with it masked.
  const masked = JSON.parse(JSON.stringify(stable).split(root).join("<root>"));
  // The fixture bundle has a fixed creation date, so its age warning changes with the calendar; ignore it.
  masked.diagnostics = masked.diagnostics.filter(
    (message: string) => !/^The lifecycle data is \d+ days old/u.test(message),
  );
  const expected = JSON.parse(await readFile(resolve("tests/fixtures/registry-equivalence.expected.json"), "utf8"));
  assert.deepEqual(masked, expected);
  assert.equal(new Set(stable.findings.map((finding) => finding.ruleId)).size, 17);
});

test("each migrated registry reads back as the v1 rules it replaced", async () => {
  const snapshots = (await readdir(resolve("tests/fixtures/registry-v1"))).filter((name) => name.endsWith(".json"));
  assert.ok(snapshots.length > 0);
  for (const name of snapshots) {
    const v1 = JSON.parse(await readFile(resolve("tests/fixtures/registry-v1", name), "utf8")) as { rules: unknown[] };
    const v2 = await legacyRegistry(name.replace(/\.json$/, ""));
    assert.equal(v2.schemaVersion, "ebb.registry.v2", `${name} is migrated`);
    const views = v2.rules.slice(0, v1.rules.length).map((rule) => {
      const view = legacyRule(rule);
      // v2 adds when each source was retrieved; that evidence is not part of the v1 rule shape.
      return { ...view, sources: rule.sources.map(({ accessedAt: _accessedAt, ...source }) => source) };
    });
    assert.deepEqual(views, v1.rules, name);
  }
});
