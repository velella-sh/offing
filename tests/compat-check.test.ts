import assert from "node:assert/strict";
import test from "node:test";

import { findIncompatibilities } from "../src/compat-check/evaluate.js";
import { renderHtml } from "../src/reporters/html.js";
import { renderText } from "../src/reporters/text.js";
import type { ScanResult } from "../src/domain.js";
import { repository } from "./temp-repository.js";

const manifest = (dependencies: Record<string, string>) => JSON.stringify({ dependencies }, null, 2);
const pom = (version: string) =>
  `<project><dependencies><dependency><groupId>org.postgresql</groupId><artifactId>postgresql</artifactId><version>${version}</version></dependency></dependencies></project>`;
const renv = (r: string) =>
  JSON.stringify({ R: { Version: r }, Packages: { DESeq2: { Source: "Bioconductor", Version: "1.44.0" } } }, null, 2);
const wrapper = (version: string) =>
  `distributionUrl=https\\://services.gradle.org/distributions/gradle-${version}-bin.zip\n`;

/** Each domain as a repository whose runtime is the only thing that differs between passing and failing. */
const DOMAINS: readonly [string, (runtime: string) => Record<string, string>, string, string][] = [
  ["javascript", (node) => ({ "package.json": manifest({ next: "15.0.0" }), ".nvmrc": node }), "22", "16"],
  ["python", (python) => ({ "requirements.txt": "django==5.0.1\n", ".python-version": python }), "3.12", "3.8"],
  ["database-driver", (java) => ({ "pom.xml": pom("42.7.15"), ".java-version": java }), "17", "7"],
  [
    "build-tool",
    (java) => ({ "gradle/wrapper/gradle-wrapper.properties": wrapper("8.5"), ".java-version": java }),
    "17",
    "25",
  ],
  ["bioconductor", (r) => ({ "renv.lock": renv(r) }), "4.4.1", "4.3.0"],
];

for (const [domain, files, supported, rejected] of DOMAINS) {
  test(`compat-check: ${domain} passes and fails on the stated runtime`, async (t) => {
    assert.deepEqual(await findIncompatibilities(await repository(t, files(supported))), []);
    const found = await findIncompatibilities(await repository(t, files(rejected)));
    assert.equal(found.length, 1);
    assert.equal(found[0]?.domain, domain);
    assert.match(found[0]?.source.url ?? "", /^https:/);
    assert.ok(found[0]?.constraint);
  });
}

test("compat-check: a missing side and a sibling workspace yield nothing", async (t) => {
  const alone = await repository(t, { "package.json": manifest({ next: "15.0.0" }) });
  assert.deepEqual(await findIncompatibilities(alone), []);
  const siblings = await repository(t, {
    "web/package.json": manifest({ next: "15.0.0" }),
    "tools/.nvmrc": "16",
  });
  assert.deepEqual(await findIncompatibilities(siblings), []);
});

test("compat-check: text and HTML show both sides and the source; ignored paths are left out", async (t) => {
  const root = await repository(t, { "package.json": manifest({ next: "15.0.0" }), ".nvmrc": "16" });
  const incompatibilities = await findIncompatibilities(root);
  const result: ScanResult = {
    schemaVersion: "offing.scan.v1",
    root,
    scannedAt: "2026-01-01T00:00:00.000Z",
    findings: [],
    diagnostics: [],
    incompatibilities,
  };
  for (const report of [renderText(result), renderHtml(result)]) {
    assert.match(report, /next 15\.0\.0 \(package\.json:\d+\)/);
    assert.match(report, /nodejs 16 \(\.nvmrc:1\)/);
    assert.ok(report.includes(incompatibilities[0]?.source.url ?? "missing"));
  }
  assert.deepEqual(await findIncompatibilities(root, (path) => path === ".nvmrc"), []);
});
