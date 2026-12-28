import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Ajv2020 } from "ajv/dist/2020.js";

import type { CiGateEvidence, CiGatePolicy } from "../src/ci-gate/contracts.js";
import { evaluateCiDecision } from "../src/ci-gate/evaluate.js";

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
