import assert from "node:assert/strict";
import { test } from "node:test";
import { auditRequiredChecks } from "../src/required-check-readiness/audit.js";
import { requiredChecks } from "../src/required-check-readiness/rules.js";

const path = ".github/workflows/ci.yml";
const source = [
  "on:",
  "  pull_request:",
  "    paths-ignore: ['docs/**']",
  "permissions:",
  "  contents: read",
  "jobs:",
  "  a:",
  "    name: lifecycle",
  "    if: github.event_name == 'pull_request'",
  "  b:",
  "    name: lifecycle",
].join("\n");

test("reports docs-only path filters, duplicate/conditional jobs, and queue intent", () => {
  const facts = { branch: "main", checks: ["lifecycle", "missing"], source: "ruleset 7", queue: true };
  const enabled = auditRequiredChecks([{ path, source }], requiredChecks(facts, "main"));
  assert.equal(enabled.checks[0]?.pullRequest, true);
  assert.equal(enabled.checks[0]?.writePermissions, false);
  assert.ok((enabled.checks[0]?.line ?? 0) > 6);
  assert.deepEqual(
    enabled.risks.map(({ code }) => code),
    [
      "ambiguous-check",
      "missing-merge-group",
      "trigger-filter",
      "conditional-job",
      "missing-merge-group",
      "trigger-filter",
      "missing-check",
    ],
  );
  const disabled = auditRequiredChecks([{ path, source }], requiredChecks({ ...facts, queue: false }, "main"));
  assert.ok(disabled.risks.every(({ code }) => code !== "missing-merge-group"));
  const broken = auditRequiredChecks([{ path, source: "jobs: [" }], requiredChecks(undefined, "main"));
  assert.equal(broken.risks[0]?.code, "unreadable-workflow");
});
