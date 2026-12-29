import assert from "node:assert/strict";
import { resolve } from "node:path";
import { test } from "node:test";

import { determinismCheck } from "../src/conformance/checks/determinism.js";
import { evidenceCheck } from "../src/conformance/checks/evidence.js";
import { locationsCheck } from "../src/conformance/checks/locations.js";
import { malformedInputCheck } from "../src/conformance/checks/malformed.js";
import { zeroFindingsCheck } from "../src/conformance/checks/zero.js";
import { runDetectorConformance } from "../src/conformance/index.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { nixBazelDetector } from "../src/detectors/nix-bazel.js";

const fixtures = resolve("tests/fixtures/nix-bazel");

test("nix-bazel passes detector conformance", async () => {
  await runDetectorConformance({
    detector: nixBazelDetector,
    fixtures: [{ name: "nix-bazel zero findings", root: resolve(fixtures, "zero"), expectedFindings: [] }],
    checks: [determinismCheck, zeroFindingsCheck],
  });
  await runDetectorConformance({
    detector: nixBazelDetector,
    fixtures: [{ name: "nix-bazel malformed input", root: resolve(fixtures, "malformed"), expectedFindings: [] }],
    checks: [malformedInputCheck],
  });
});

test("reports the ended channel and Bazel versions at their exact lines", async () => {
  const root = resolve(fixtures, "positive");
  const findings = await nixBazelDetector.scan({ root });
  assert.deepEqual(
    findings.map((finding) => [finding.ruleId, finding.location.path, finding.location.line]),
    [
      ["infrastructure.bazel.end-of-life-6", ".bazelversion", 1],
      ["infrastructure.bazel.end-of-life-5", "MODULE.bazel", 3],
      ["infrastructure.nixos.end-of-life-24.11", "flake.lock", 6],
    ],
  );
  await runDetectorConformance({
    detector: nixBazelDetector,
    fixtures: [{ name: "nix-bazel positive", root, expectedFindings: findings }],
    checks: [determinismCheck, evidenceCheck, locationsCheck],
  });
  assert.ok(builtInDetectors.includes(nixBazelDetector));
});
