import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { Ajv2020 } from "ajv/dist/2020.js";

import type { CiGateEvidence, CiGatePolicy } from "../src/ci-gate/contracts.js";
import { evaluateCiDecision } from "../src/ci-gate/evaluate.js";
import { collectCiEvidence } from "../src/ci-gate/evidence.js";
import { findingFingerprint } from "../src/baseline.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";

const evidence: CiGateEvidence = {
  introduced: [{ id: "new", severity: "high", fixable: false, eligible: true }],
  existing: [{ id: "existing", severity: "critical", fixable: false, eligible: true }],
  resolved: ["resolved"],
  policyViolations: 0,
};

test("the portable decision distinguishes every status and validates exit mappings", async () => {
  const schema = JSON.parse(
    await readFile(new URL("../../schemas/ci-decision.v1.schema.json", import.meta.url), "utf8"),
  );
  const validate = new Ajv2020().compile(schema);
  const observe: CiGatePolicy = { id: "observe", mode: "observe" };
  const protect: CiGatePolicy = { id: "protect", mode: "protect", threshold: "high" };
  const enforce: CiGatePolicy = { id: "enforce", mode: "enforce" };
  const reportOnly = evaluateCiDecision(evidence, observe, "high");
  const failure = evaluateCiDecision(evidence, protect, "high");
  const pass = evaluateCiDecision({ ...evidence, introduced: [] }, protect, "high");
  const blocked = evaluateCiDecision({ ...evidence, introduced: [] }, enforce, "high");
  const missing = evaluateCiDecision({ unavailable: "inconclusive", reason: "missing-base" }, protect, "high");
  const failed = evaluateCiDecision({ unavailable: "error", reason: "scan-failed" }, enforce, "high");
  const decisions = [reportOnly, failure, pass, blocked, missing, failed];
  assert.deepEqual(
    decisions.map(({ status, exitCode }) => [status, exitCode]),
    [
      ["report-only", 0],
      ["policy-fail", 1],
      ["pass", 0],
      ["policy-fail", 1],
      ["inconclusive", 3],
      ["error", 5],
    ],
  );
  assert.deepEqual(failure.findings, { introduced: ["new"], existing: ["existing"], resolved: ["resolved"] });
  for (const decision of decisions) assert.ok(validate(decision), JSON.stringify(validate.errors));
  assert.equal(validate({ ...missing, exitCode: 0 }), false);
});

test("CI evidence counts fixes per finding and respects an active path exception", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-ci-evidence-"));
  t.after(() => rm(root, { force: true, recursive: true }));
  await writeFile(join(root, "Dockerfile"), "FROM node:20-alpine\n");
  const head = await scanRepository(root, builtInDetectors, { scannedAt: "2026-12-28T00:00:00.000Z" });
  const image = head.findings.find(({ detector }) => detector === "container");
  assert.ok(image);
  const unrelated = { ...image, id: "sample-unrelated", detector: "unsupported", ruleId: "unsupported.finding" };
  const result = await collectCiEvidence(
    { ...head, findings: [] },
    { ...head, findings: [image, unrelated] },
    {
      today: "2026-12-28",
      policy: {
        rules: [{ id: "images", ecosystem: "container", severity: "high" }],
        exceptions: [
          { ecosystem: "container", path: "Dockerfile", expires: "2027-01-01", reason: "Fixture migration" },
        ],
      },
    },
  );
  const byId = new Map(result.introduced.map((finding) => [finding.id, finding]));
  assert.equal(byId.get(findingFingerprint(image))?.fixable, true);
  assert.equal(byId.get(findingFingerprint(image))?.eligible, false);
  assert.equal(byId.get(findingFingerprint(unrelated))?.fixable, false);
  assert.equal(byId.get(findingFingerprint(unrelated))?.eligible, true);
});
