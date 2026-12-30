import { dpkg, tree } from "./os-depth-fixtures.js";
import { renderHtml } from "../src/reporters/html.js";
import type { Finding } from "../src/domain.js";
import { containerDetector } from "../src/detectors/container/index.js";
import assert from "node:assert/strict";
import { readdir } from "node:fs/promises";
import { after, afterEach, beforeEach, test } from "node:test";

import { configureActiveData } from "@velella/ebb/data";
import { scanRepository } from "../src/engine/index.js";
import { renderJson, renderText } from "../src/reporters.js";
import { renderFindingText } from "../src/reporters/text.js";
import { DETECTOR_API_VERSION } from "../src/sdk.js";
import type { Detector } from "../src/sdk.js";
import { cleanupScratch, detectorOf, scratch } from "./engine-helpers.js";

after(cleanupScratch);
beforeEach(() => configureActiveData({ pinnedVersion: "bundled" }));
afterEach(() => configureActiveData());

test("scan result is deterministic apart from its timestamp", async () => {
  const detector: Detector = {
    apiVersion: DETECTOR_API_VERSION,
    id: "fixture",
    async scan() {
      return [
        {
          id: "fixture:two",
          ruleId: "two",
          title: "Second",
          summary: "Second finding",
          severity: "low",
          location: { path: "b.txt" },
          sources: [{ title: "Official source", url: "https://example.com/two" }],
        },
        {
          id: "fixture:one",
          ruleId: "one",
          title: "First",
          summary: "First finding",
          severity: "high",
          location: { path: "a.txt", line: 4 },
          sources: [{ title: "Official source", url: "https://example.com/one" }],
          usages: [
            {
              kind: "call",
              language: "typescript",
              symbol: "example.run",
              location: { path: "src/example.ts", line: 3, column: 1 },
              excerpt: "example.run();",
            },
          ],
          impact: { usageCount: 1, affectedFiles: 1, level: "low" },
        },
      ];
    },
  };

  const result = await scanRepository(".", [detector]);

  assert.deepEqual(
    result.findings.map((finding) => finding.id),
    ["fixture:one", "fixture:two"],
  );
  assert.match(renderText(result), /HIGH First/);
  assert.match(renderText(result), /Impact: low \(1 usages across 1 files\)/);
  assert.match(renderText(result), /src\/example\.ts:3/);
  assert.equal(JSON.parse(renderJson(result)).schemaVersion, "offing.scan.v1");
});

test("scan without detectors explains the current state", async () => {
  const result = await scanRepository(".");

  assert.equal(result.findings.length, 0);
  assert.equal(result.diagnostics.length, 1);
});

test("reports optional detector classifications in JSON and text", async () => {
  const detector: Detector = {
    apiVersion: DETECTOR_API_VERSION,
    id: "fixture",
    async scan() {
      return [];
    },
    async analyze() {
      return {
        findings: [],
        unclassified: [
          {
            component: "owner/action",
            reference: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            reason: "unknown-sha",
            location: { path: ".github/workflows/ci.yml", line: 4 },
          },
        ],
      };
    },
  };

  const result = await scanRepository(".", [detector]);
  const json = JSON.parse(renderJson(result)) as { unclassified: { count: number; references: unknown[] } };

  assert.equal(json.unclassified.count, 1);
  assert.equal(json.unclassified.references.length, 1);
  assert.match(renderText(result), /Unclassified: 1 pinned reference \(use JSON output for details\)/);
});

test("an incompatible detector stops the scan before it runs", async () => {
  const root = await scratch("incompatible");
  let ran = false;
  const detector = {
    ...detectorOf("bad", {
      scan: async () => {
        ran = true;
        return [];
      },
    }),
    apiVersion: "0",
  } as unknown as Detector;
  await assert.rejects(scanRepository(root, [detector], { noCache: true }), /Unsupported detector API/);
  assert.equal(ran, false);
});

test("a scan without detectors does not write a scan manifest", async () => {
  const root = await scratch("no-detector-cache");
  const cacheDirectory = await scratch("cache-no-detector");
  await scanRepository(root, [], { cacheDirectory });
  assert.deepEqual(await readdir(cacheDirectory), []);
});

async function scanWithSupport(files: Record<string, string>, support?: object[]) {
  const root = await tree({ ...files, ...(support ? { ".offing.json": JSON.stringify({ support }) } : {}) });
  return scanRepository(root, [containerDetector], { noCache: true, scannedAt: "2026-07-01T00:00:00.000Z" });
}

const pro = { provider: "ubuntu-pro", entitlement: "active" };
const redis = {
  "etc/os-release": "ID=ubuntu\nVERSION_ID=24.04\n",
  "var/lib/dpkg/status": dpkg("redis", "5:7.0.15-1build2"),
};
const find = (findings: readonly Finding[], prefix: string) => findings.find(({ ruleId }) => ruleId.startsWith(prefix));

test("Ubuntu Pro changes a package result only when it is declared and active", async () => {
  const without = find((await scanWithSupport(redis)).findings, "distro.ubuntu.redis");
  assert.equal(without?.severity, "high");
  assert.equal(without?.support, undefined);
  for (const other of [
    { ...pro, entitlement: "inactive" },
    { ...pro, release: "22.04" },
  ]) {
    assert.deepEqual(
      find((await scanWithSupport(redis, [other])).findings, "distro.ubuntu.redis")?.deadline,
      without?.deadline,
    );
  }
  const result = await scanWithSupport(redis, [{ ...pro, plan: "esm-apps" }]);
  const declared = find(result.findings, "distro.ubuntu.redis");
  assert.equal(declared?.deadline, "2034-04-25");
  assert.equal(declared?.severity, "low");
  assert.deepEqual(declared?.support, { provider: "ubuntu-pro", plan: "esm-apps" });
  const line = /Relies on support: ubuntu-pro esm-apps/;
  assert.match(renderText(result), line);
  assert.ok(declared);
  assert.match(renderFindingText(declared), line);
  assert.match(renderHtml(result), /Relies on support.*ubuntu-pro esm-apps/);
  assert.equal(JSON.stringify(result).includes("offingSupport"), false);
});
