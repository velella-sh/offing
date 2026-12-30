import { resolve } from "node:path";
import { test } from "node:test";

import { determinismCheck } from "../src/conformance/checks/determinism.js";
import { malformedInputCheck } from "../src/conformance/checks/malformed.js";
import { zeroFindingsCheck } from "../src/conformance/checks/zero.js";
import { runDetectorConformance } from "../src/conformance/index.js";
import { myLangDetector } from "../src/detectors/my-lang.js";

const fixtures = resolve("tests/fixtures/my-lang");

test("my-lang passes detector conformance", async () => {
  await runDetectorConformance({
    detector: myLangDetector,
    fixtures: [{ name: "my-lang zero findings", root: resolve(fixtures, "zero"), expectedFindings: [] }],
    checks: [determinismCheck, zeroFindingsCheck],
  });

  // Malformed input must never crash a scan and never produce a bogus finding.
  await runDetectorConformance({
    detector: myLangDetector,
    fixtures: [{ name: "my-lang malformed input", root: resolve(fixtures, "malformed"), expectedFindings: [] }],
    checks: [malformedInputCheck],
  });
});

// Add a fixture directory with a deprecated declaration under tests/fixtures/my-lang/ for every rule you
// write, and list the findings you expect from it:
//
//   fixtures: [{ name: "deprecated <thing>", root: resolve(fixtures, "<directory>"), expectedFindings: [ ... ] }],
