import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { evaluateFix } from "../src/fix-outcome-verification/verify.js";
import { fixVerified, renderFixEvaluation } from "../src/fix-outcome-verification/render.js";
import { recordFixTargets } from "../src/fix-outcome-verification/targets.js";
import { body, evidence, finding, path, plan } from "./fix-outcome-fixture.js";
import { fixtureRoot } from "./upgrade-completeness-fixture.js";

test("rescans isolated bytes twice and separates unrelated, new, remaining and unstable results", async (t) => {
  const root = await fixtureRoot(t);
  await writeFile(join(root, path), body);
  const old = evidence([finding("target", 7), finding("debt", 9)], root);
  const manifest = recordFixTargets(old.findings, plan);
  let scans = 0;
  const exercise = async (after: ReturnType<typeof finding>[], nonRepeat = false) => {
    return evaluateFix(old, manifest, plan.patches, async (copy) => {
      assert.notEqual(copy, root);
      assert.match(await readFile(join(copy, path), "utf8"), /checkout@v5/);
      const findings = after.slice();
      if (nonRepeat && scans % 2 === 0) findings.push(finding("unstable", 14));
      scans++;
      return evidence(findings, copy);
    });
  };
  const clean = await exercise([finding("debt", 9)]);
  assert.equal(fixVerified(clean), true);
  assert.match(renderFixEvaluation(clean), /1 resolved, 0 remaining, 0 ambiguous, 0 introduced, 1 unrelated/);
  const incomplete = await exercise([finding("target", 7), finding("new", 10)]);
  assert.equal(fixVerified(incomplete), false);
  assert.match(renderFixEvaluation(incomplete), /1 remaining, 0 ambiguous, 1 introduced/);
  assert.match(renderFixEvaluation(await exercise([], true)), /Repeatable: no/);
  const failed = await evaluateFix(old, manifest, plan.patches, async () => {
    throw new Error("failed");
  });
  assert.equal(failed.status, "unavailable");
  assert.match(renderFixEvaluation(failed), /snapshot-or-scan-failed/);
  const partial = await evaluateFix(old, manifest, plan.patches, async (copy) => ({
    ...evidence([], copy),
    diagnostics: ["detector did not finish"],
  }));
  assert.match(renderFixEvaluation(partial), /incomplete-scan/);
  assert.equal(await readFile(join(root, path), "utf8"), body);
});
