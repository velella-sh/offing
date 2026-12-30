import assert from "node:assert/strict";
import { cp, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, test } from "node:test";

import { determinismCheck } from "../src/conformance/checks/determinism.js";
import { evidenceCheck } from "../src/conformance/checks/evidence.js";
import { locationsCheck } from "../src/conformance/checks/locations.js";
import { malformedInputCheck } from "../src/conformance/checks/malformed.js";
import { zeroFindingsCheck } from "../src/conformance/checks/zero.js";
import { runDetectorConformance } from "../src/conformance/index.js";
import { gameEnginesDetector } from "../src/detectors/game-engines.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { moreLanguagesDetector } from "../src/detectors/more-languages.js";
import {
  parseCabal,
  parseCpanfile,
  parseJuliaManifest,
  parseJuliaProject,
  parseStackYaml,
} from "../src/detectors/more-languages/parse.js";
import { phpDetector } from "../src/detectors/php/index.js";
import { restoreFixtureNames } from "../src/fixture-names.js";
import type { Detector } from "../src/sdk.js";

const temporaryRoots: string[] = [];

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

/** A copy of one fixture with its manifests under their real names (decision 0027). */
async function fixture(directory: string, name: string): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-declarations-"));
  temporaryRoots.push(root);
  await cp(resolve("tests/fixtures", directory, name), root, { recursive: true });
  await restoreFixtureNames(root);
  return root;
}

async function check(detector: Detector, directory: string, expected: [string, string, number][]): Promise<void> {
  const root = await fixture(directory, "positive");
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
    fixtures: [{ name: `${directory} zero`, root: await fixture(directory, "zero"), expectedFindings: [] }],
    checks: [determinismCheck, zeroFindingsCheck],
  });
}

test("game-engines reports an ended Godot line", async () => {
  await check(gameEnginesDetector, "game-engines", [
    ["infrastructure.godot.end-of-life-4.2", "project.godot", 6],
    ["infrastructure.unity.end-of-life-2021.3", "unity/ProjectSettings/ProjectVersion.txt", 1],
  ]);
});

test("more-languages reports constraints that allow only ended lines", async () => {
  await check(moreLanguagesDetector, "more-languages", [
    ["infrastructure.julia.end-of-life-1.6", "Manifest.toml", 1],
    ["infrastructure.julia.end-of-life-1.6", "Project.toml", 2],
    ["infrastructure.perl.end-of-life-5.28", "cpanfile", 1],
    ["infrastructure.lua.end-of-life-5.3", "old-1.0-1.rockspec", 3],
    ["haskell.ghc.deprecated-9.4", "old.cabal", 2],
    ["haskell.ghc.deprecated-9.2", "stack.yaml", 2],
  ]);
});

test("php reports ended Drupal core requirements and skips contrib", async () => {
  await check(phpDetector, "drupal", [
    ["php.drupal.end-of-life-9", "composer.json", 3],
    ["php.drupal.end-of-life-7", "legacy.info", 2],
    ["php.drupal.end-of-life-9", "modules/custom/site/site.info.yml", 3],
  ]);
});

test("php reports WordPress headers, core, and Magento", async () => {
  await check(phpDetector, "wordpress", [
    ["php.magento.end-of-life-2.3", "composer.json", 3],
    ["php.runtime.eol-7.4", "plugin/plugin.php", 4],
    ["php.wordpress.end-of-support-4.7-7.1", "plugin/readme.txt", 3],
    ["php.wordpress.end-of-life-4.1-4.6", "wordpress/wp-includes/version.php", 2],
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

test("GHC and Julia declarations keep each written form's bounds", () => {
  const julia = (compat: string): string | undefined => parseJuliaProject(`[compat]\njulia = "${compat}"`)[0]?.value;
  assert.equal(julia("~1.6.2, ~1, =1.6.7, ^1.6"), "~> 1.6 || ^1 || 1.6.7 || ^1.6");
  assert.equal(julia("1.6 - 1.7"), "unreadable");
  assert.deepEqual(parseJuliaProject("[deps]\njulia = \"1\""), []);
  assert.deepEqual(parseJuliaManifest("manifest_format = \"2.0\""), []);
  const cabal = "tested-with: GHC == { 9.2.8, 9.4.7 }\n  -- a comment\n  , GHC >= 9.4 && < 9.6\nname: x";
  assert.equal(parseCabal(cabal)[0]?.value, "==9.2.8 || ==9.4.7 || >= 9.4   < 9.6");
  assert.deepEqual(parseCabal("name: x"), []);
  assert.deepEqual(parseStackYaml("snapshot: ghc-9.4.7")[0]?.value, "9.4.7");
});
