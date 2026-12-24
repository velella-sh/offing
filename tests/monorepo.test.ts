import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { after, before, test } from "node:test";
import { promisify } from "node:util";

import { goWorkUses } from "../src/detectors/go/parse-go-work.js";
import { annotatePackages, discoverPackages, packageGroups } from "../src/monorepo.js";
import { rankByExposure } from "../src/exposure.js";
import { renderMarkdown } from "../src/reporters/markdown.js";
import { renderSarif } from "../src/reporters/sarif.js";
import { renderText } from "../src/reporters/text.js";
import { copyFixtureTree } from "./fixture-copies.js";
import type { Finding, ScanResult } from "../src/domain.js";

const execute = promisify(execFile);
const root = resolve(import.meta.dirname, "../..");
const copies: string[] = [];
let samplesRoot = "";
before(async () => {
  samplesRoot = await copyFixtureTree(resolve(root, "tests/fixtures/monorepo"), copies);
});
after(async () => {
  await Promise.all(copies.map((copy) => rm(copy, { recursive: true, force: true })));
});
const sample = (tool: string): string => join(samplesRoot, tool);
const env = { ...process.env, OFFING_DATA_VERSION: "bundled", OFFING_NO_CACHE: "1" };
const offing = async (...args: string[]): Promise<string> =>
  (await execute(process.execPath, [resolve(root, "dist/src/cli.js"), ...args], { env })).stdout;
const scan = async (...args: string[]): Promise<ScanResult> =>
  JSON.parse(await offing("scan", ...args, "--json", "--fail-on", "none"));

/** In every sample `app` depends on `ui`, which depends on `core`, and the risk sits in `core`. */
const samples = [
  { tool: "npm", core: "@s/core", app: "@s/app" },
  { tool: "turbo", core: "@s/core", app: "@s/app" },
  { tool: "nx", core: "@s/core", app: "@s/app" },
  { tool: "cargo", core: "core-lib", app: "app" },
  { tool: "go", core: "example.com/core", app: "example.com/app" },
  { tool: "uv", core: "core-lib", app: "app" },
];

for (const { tool, core, app } of samples) {
  test(`${tool}: a finding in the core package reaches all three dependents`, async () => {
    const found = (await discoverPackages(sample(tool))).find((entry) => entry.name === core);
    assert.equal(found?.tool, tool);
    const inCore = (await scan(sample(tool))).findings.filter((finding) => finding.packages?.includes(core));
    assert.ok(inCore.length > 0);
    for (const finding of inCore) assert.equal(finding.affectedPackages, 3);
    const narrowed = await scan(sample(tool), "--package", core);
    assert.deepEqual(
      narrowed.findings.map((finding) => finding.id),
      inCore.map((finding) => finding.id),
    );
    assert.ok(
      (await scan(sample(tool), "--package", app)).findings.every((finding) => finding.packages?.includes(app)),
    );
  });
}

test("reports group by package and show the count", async () => {
  const text = await offing("scan", sample("npm"), "--fail-on", "none", "--show-all");
  assert.match(text, /Affected packages: 3 \(found in @s\/core\)/);
  assert.match(text, /Package @s\/core \(1\)/);
  const markdown = await offing("scan", sample("npm"), "--fail-on", "none", "--show-all", "--format", "markdown");
  assert.match(markdown, /## Packages/);
  const sarif = await offing("scan", sample("npm"), "--fail-on", "none", "--format", "sarif");
  assert.match(sarif, /"offingAffectedPackages": 3/);
});

test("--package refuses an unknown name and a repository without workspaces", async () => {
  await assert.rejects(offing("scan", sample("npm"), "--package", "nope"), /Unknown package: nope\. Packages: /);
  await assert.rejects(offing("scan", sample("npm/packages/core"), "--package", "x"), /declares workspace packages/);
  await assert.rejects(offing("explain", "x", sample("npm"), "--package", "x"), /only available for the scan command/);
});

test("a finding outside every package reaches none, and a dependency cycle ends", () => {
  const finding = (path: string): Finding => ({
    id: path,
    ruleId: "r",
    detector: "d",
    title: "t",
    summary: "s",
    severity: "low",
    confidence: "exact",
    location: { path },
    sources: [],
  });
  const result: ScanResult = {
    schemaVersion: "offing.scan.v1",
    root: "/r",
    scannedAt: "",
    diagnostics: [],
    findings: [finding("ci.yml"), finding("a/x")],
  };
  const annotated = annotatePackages(result, [
    { name: "a", directory: "a", tool: "npm", dependsOn: ["b"] },
    { name: "b", directory: "b", tool: "npm", dependsOn: ["a"] },
  ]);
  assert.deepEqual(
    annotated.findings.map((entry) => entry.affectedPackages),
    [0, 2],
  );
  assert.deepEqual(
    rankByExposure(annotated.findings).map((entry) => entry.id),
    ["a/x", "ci.yml"],
  );
  assert.deepEqual(
    packageGroups(annotated.findings).map((group) => group.name),
    ["a"],
  );
  assert.equal(annotatePackages(result, []), result);
});

test("go.work use directives are read in both forms", () => {
  assert.deepEqual(goWorkUses('go 1.22\nuse (\n  ./a // one\n  "./b"\n)\nuse .\n'), ["./a", "./b", "."]);
});

const reported = (findings: Partial<Finding>[]): ScanResult => ({
  schemaVersion: "offing.scan.v1",
  root: "/r",
  scannedAt: "",
  diagnostics: [],
  findings: findings.map((fields, index) => ({
    id: `id-${index}`,
    ruleId: "r",
    detector: "d",
    title: `title ${index}`,
    summary: "s",
    severity: "low",
    confidence: "exact",
    location: { path: `a/${index}`, line: 1 },
    sources: [],
    ...fields,
  })),
});

test("text and Markdown list each package with its findings and the widest reach", () => {
  const result = reported([
    { packages: ["a"], affectedPackages: 2 },
    { packages: ["a"], affectedPackages: 5 },
    { affectedPackages: 0 },
  ]);
  const markdown = renderMarkdown(result, { showAll: true });
  assert.ok(
    markdown.includes(
      "\n\n## Packages\n\n| Package | Findings | Affected packages |\n| --- | --- | --- |\n| a | title 1<br>title 0 | 5 |",
    ),
    markdown,
  );
  const text = renderText(result, { showAll: true });
  assert.ok(text.includes("\nAffected packages: 5 (found in a)\n"), text);
  assert.ok(text.includes("\nAffected packages: 0\n"), text);
  assert.ok(text.includes("\n\nPackage a (2)\n  LOW title 1 — a/1:1\n  LOW title 0 — a/0:1"), text);
});

test("outside a monorepo no report mentions packages", () => {
  const result = reported([{}]);
  assert.doesNotMatch(renderMarkdown(result, { showAll: true }), /## Packages/);
  assert.doesNotMatch(renderText(result, { showAll: true }), /Affected packages|Package /);
  assert.doesNotMatch(renderSarif(result), /offingPackages|offingAffectedPackages/);
});

test("SARIF carries the packages and their reach", () => {
  const sarif = JSON.parse(
    renderSarif(reported([{ packages: ["a"], affectedPackages: 2 }, { affectedPackages: 0 }])),
  ) as {
    runs: { results: { properties: { offingPackages: string[]; offingAffectedPackages: number } }[] }[];
  };
  assert.deepEqual(
    sarif.runs[0]?.results.map(({ properties }) => [properties.offingPackages, properties.offingAffectedPackages]),
    [
      [["a"], 2],
      [[], 0],
    ],
  );
});
