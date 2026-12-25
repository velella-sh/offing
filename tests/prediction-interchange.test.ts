import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test, type TestContext } from "node:test";

import { Ajv2020 } from "ajv/dist/2020.js";
import { predictEol } from "@velella/ebb/forecast";
import { isIsoDate } from "@velella/ebb/registry";
import { readSbom } from "@velella/ebb/sbom";
import { componentPredictions, type GatePrediction } from "../src/release-gate/prediction.js";
import type { GateReport } from "../src/release-gate/decision.js";
import { runCli } from "./cli-runner.js";

const checker = resolve("docs/spec/predicted-eol/conformance/check.mjs");
const today = ["--today", "2026-12-05"];
const window = [...today, "--support-until", "2027-03-15", "--no-data", "fail"];
const purl = "pkg:generic/golang";
const env = { OFFING_DATA_VERSION: "bundled" };

async function fixture(t: TestContext): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-interchange-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  return root;
}

function check(path: string, count: number): void {
  const result = spawnSync(process.execPath, [checker, path], { encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, new RegExp(`acc-predicted-eol: ${count} interchange predictions conform`));
}

async function gate(root: string, input: string[]): Promise<GatePrediction> {
  const response = await runCli(["release-gate", ...input, ...window, "--format", "json"], { cwd: root, env });
  assert.equal(response.code, 0, response.stderr);
  const report: GateReport = JSON.parse(response.stdout);
  const schema = JSON.parse(await readFile("schemas/release-gate.v1.schema.json", "utf8")) as object;
  const validate = new Ajv2020({ strict: false }).addFormat("date", isIsoDate).compile(schema);
  assert.ok(validate(report), JSON.stringify(validate.errors));
  const decision = report.decisions[0];
  assert.equal(decision?.verdict, "warn");
  assert.equal(decision.reasons.length, 1);
  const reason = decision.reasons[0];
  assert.equal(reason?.outcome, "warn");
  assert.equal(reason.deadline, undefined);
  assert.ok(reason.prediction);
  assert.equal(reason.prediction.confidence, "medium");
  return reason.prediction;
}

test("actual Ebb estimates produce advisory SARIF metadata and a successful strict repository gate", async (t) => {
  const root = await fixture(t);
  await writeFile(join(root, "go.mod"), "module example.com/fixture\n\ngo 1.26.0\n");
  const response = await runCli(["scan", root, ...today, "--format", "sarif", "--fail-on", "info"], { env });
  assert.equal(response.code, 0, response.stderr);
  const log = JSON.parse(response.stdout) as {
    runs: Array<{ results: unknown[]; properties: { offingPredictedEol?: GatePrediction[] } }>;
  };
  assert.deepEqual(log.runs[0]?.results, []);
  const prediction = await gate(root, [root]);
  assert.equal(prediction.purl, `${purl}@1.26`);
  assert.deepEqual(log.runs[0]?.properties.offingPredictedEol, [prediction]);
  const path = join(root, "report.sarif");
  await writeFile(path, response.stdout);
  check(path, 1);
  const historical = await runCli(["scan", root, "--today", "2026-11-01", "--format", "sarif"], { env });
  assert.equal(historical.code, 0, historical.stderr);
  assert.doesNotMatch(historical.stdout, /offingPredictedEol/);

  await writeFile(
    path,
    JSON.stringify({
      version: "2.1.0",
      runs: [{ properties: { offingPredictedEol: [{ ...prediction, confidence: "certain" }] } }],
    }),
  );
  assert.equal(spawnSync(process.execPath, [checker, path], { encoding: "utf8" }).status, 1);
});

test("legacy predictions still read, and enrichment writes predictions through Ebb", async (t) => {
  const root = await fixture(t);
  await writeFile(join(root, "go.mod"), "module example.com/fixture\n\ngo 1.26.0\n");
  const prediction = { ...(await gate(root, [root])), purl: `${purl}@1.26.0` };
  const value = JSON.stringify(prediction);
  const documents = {
    cyclonedx: {
      bomFormat: "CycloneDX",
      specVersion: "1.6",
      version: 1,
      components: [
        {
          type: "application",
          name: "golang",
          purl: prediction.purl,
          properties: [{ name: "offing:lifecycle:predictedEol:v1", value }],
        },
      ],
    },
    spdx: {
      spdxVersion: "SPDX-2.3",
      packages: [
        {
          SPDXID: "SPDXRef-Go",
          name: "golang",
          externalRefs: [
            { referenceCategory: "PACKAGE-MANAGER", referenceType: "purl", referenceLocator: prediction.purl },
          ],
          annotations: [
            {
              annotationDate: "2026-12-05T00:00:00Z",
              annotationType: "OTHER",
              annotator: "Tool: offing",
              comment: `offing:predicted-eol:v1:${value}`,
            },
          ],
        },
      ],
    },
  };
  for (const [format, input] of Object.entries(documents)) {
    const path = join(root, `${format}.json`);
    await writeFile(path, JSON.stringify(input));
    check(path, 1);
    assert.deepEqual(await gate(root, ["--sbom", path]), prediction);
    const result = await runCli(["sbom", "enrich", path], { env });
    assert.equal(result.code, 0, result.stderr);
    assert.equal(readSbom(result.stdout).components[0]?.predictions.length, 1);
    assert.deepEqual(JSON.parse(await readFile(path, "utf8")), input);
    const enriched = join(root, `enriched-${format}.json`);
    await writeFile(enriched, result.stdout);
    check(enriched, 1);
    assert.deepEqual(await gate(root, ["--sbom", enriched]), prediction);
  }
});

test("a supplied Ebb prediction must match the component, VERS range and interval", () => {
  const prediction = predictEol(purl, "1.26.0");
  assert.ok(prediction);
  for (const invalid of [
    { ...prediction, purl: "pkg:npm/example" },
    { ...prediction, lineVers: "vers:golang/>=1.27.0" },
    { ...prediction, lineVers: "invalid VERS" },
    { ...prediction, predictedEnd: { ...prediction.predictedEnd, high: "2024-01-01" } },
    { ...prediction, evidence: [{ kind: "policy" as const, url: "file:///private", accessedAt: "2026-01-01" }] },
  ]) {
    assert.deepEqual(componentPredictions(purl, "1.26.0", {}, "cyclonedx", [invalid]), []);
  }
});
