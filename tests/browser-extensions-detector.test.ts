import assert from "node:assert/strict";
import { resolve } from "node:path";
import { test } from "node:test";

import { determinismCheck } from "../src/conformance/checks/determinism.js";
import { malformedInputCheck } from "../src/conformance/checks/malformed.js";
import { zeroFindingsCheck } from "../src/conformance/checks/zero.js";
import { runDetectorConformance } from "../src/conformance/index.js";
import { browserExtensionsDetector } from "../src/detectors/browser-extensions.js";

const fixtures = resolve("tests/fixtures/browser-extensions");

async function findings(directory: string) {
  const found = await browserExtensionsDetector.scan({ root: resolve(fixtures, directory) });
  return found.map(({ ruleId, location, summary }) => ({ ruleId, line: location.line, summary }));
}

test("browser-extensions passes detector conformance", async () => {
  await runDetectorConformance({
    detector: browserExtensionsDetector,
    fixtures: [{ name: "browser-extensions zero findings", root: resolve(fixtures, "zero"), expectedFindings: [] }],
    checks: [determinismCheck, zeroFindingsCheck],
  });

  // Malformed input must never crash a scan and never produce a bogus finding.
  await runDetectorConformance({
    detector: browserExtensionsDetector,
    fixtures: [
      { name: "browser-extensions malformed input", root: resolve(fixtures, "malformed"), expectedFindings: [] },
    ],
    checks: [malformedInputCheck],
  });
});

test("a Manifest V2 extension is reported with the migration guide", async () => {
  const found = await findings("mv2");
  assert.deepEqual(
    found.map(({ ruleId, line }) => [ruleId, line]),
    [
      ["browser-extension.chrome.manifest-v2", 3],
      ["browser-extension.edge-consumer.manifest-v2", 3],
    ],
  );
  for (const { summary } of found) assert.match(summary, /developer\.chrome\.com\/docs\/extensions\/develop\/migrate/);
});

test("keys that Manifest V3 replaced or deprecated are reported on their own lines", async () => {
  assert.deepEqual(
    (await findings("mv3-keys")).map(({ ruleId, line }) => [ruleId, line]),
    [
      ["browser-extension.chrome.manifest-key.browser-action", 5],
      ["browser-extension.chrome.manifest-key.page-action", 6],
      ["browser-extension.firefox.manifest-key.browser-style", 8],
    ],
  );
});
