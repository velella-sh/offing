import assert from "node:assert/strict";
import { resolve } from "node:path";
import { test } from "node:test";

import { determinismCheck } from "../src/conformance/checks/determinism.js";
import { evidenceCheck } from "../src/conformance/checks/evidence.js";
import { locationsCheck } from "../src/conformance/checks/locations.js";
import { malformedInputCheck } from "../src/conformance/checks/malformed.js";
import { zeroFindingsCheck } from "../src/conformance/checks/zero.js";
import { runDetectorConformance } from "../src/conformance/index.js";
import { gameEnginesDetector } from "../src/detectors/game-engines.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { moreLanguagesDetector } from "../src/detectors/more-languages.js";
import { parseCpanfile } from "../src/detectors/more-languages/parse.js";
import { phpDetector } from "../src/detectors/php/index.js";
import type { Detector } from "../src/sdk.js";

async function check(detector: Detector, directory: string, expected: [string, string, number][]): Promise<void> {
  const root = resolve("tests/fixtures", directory, "positive");
  const findings = await detector.scan({ root });
  assert.deepEqual(
    findings.map((finding) => [finding.ruleId, finding.location.path, finding.location.line]),
    expected,
  );
  await runDetectorConformance({
    detector,
    fixtures: [{ name: `${directory} positive`, root, expectedFindings: findings }],
    checks: [determinismCheck, evidenceCheck, locationsCheck],
  });
  await runDetectorConformance({
    detector,
    fixtures: [{ name: `${directory} zero`, root: resolve("tests/fixtures", directory, "zero"), expectedFindings: [] }],
    checks: [determinismCheck, zeroFindingsCheck],
  });
}

test("game-engines reports an ended Godot line", async () => {
  await check(gameEnginesDetector, "game-engines", [["infrastructure.godot.end-of-life-4.2", "project.godot", 6]]);
});

test("more-languages reports constraints that allow only ended lines", async () => {
  await check(moreLanguagesDetector, "more-languages", [
    ["infrastructure.perl.end-of-life-5.28", "cpanfile", 1],
    ["infrastructure.lua.end-of-life-5.3", "old-1.0-1.rockspec", 3],
  ]);
});

test("php reports ended Drupal core requirements and skips contrib", async () => {
  await check(phpDetector, "drupal", [
    ["php.drupal.end-of-life-9", "composer.json", 3],
    ["php.drupal.end-of-life-7", "legacy.info", 2],
    ["php.drupal.end-of-life-9", "modules/custom/site/site.info.yml", 3],
  ]);
});

test("the new detectors read malformed files safely and are built in", async () => {
  for (const [detector, directory] of [
    [gameEnginesDetector, "game-engines"],
    [moreLanguagesDetector, "more-languages"],
  ] as const) {
    await runDetectorConformance({
      detector,
      fixtures: [
        {
          name: `${directory} malformed`,
          root: resolve("tests/fixtures", directory, "malformed"),
          expectedFindings: [],
        },
      ],
      checks: [malformedInputCheck],
    });
    assert.ok(builtInDetectors.includes(detector));
  }
});

test("a cpanfile version keeps Perl's decimal and dotted forms apart", () => {
  const values = (text: string): string[] => parseCpanfile(text).map((found) => found.value);
  assert.deepEqual(values("requires 'perl', '5.008001';"), [">= 5.8.1"]);
  assert.deepEqual(values('requires perl => ">= v5.26.0, < 5.034";'), []);
  assert.deepEqual(values('requires "perl" => ">= v5.26.0, < 5.034";'), [">= v5.26.0, < 5.34.0"]);
});
