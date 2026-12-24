import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";

import { scanDemo } from "../src/demo.js";
import type { Finding } from "../src/domain.js";
import { estimateEffort } from "../src/effort.js";
import { buildPlan } from "../src/plan-build.js";
import type { PublicReceipt } from "../src/public-receipts.js";
import { renderPlanText } from "../src/plan-render.js";
import { renderSarif } from "../src/reporters/sarif.js";
import { renderText } from "../src/reporters/text.js";
import { runScanRequest } from "../src/scan-request.js";

const usage = (path: string, symbol: string) => ({
  kind: "call" as const,
  language: "javascript" as const,
  symbol,
  location: { path, line: 1 },
  excerpt: symbol,
});

const finding: Finding = {
  id: "f",
  ruleId: "example.rule",
  detector: "npm",
  title: "Example",
  summary: "Example.",
  severity: "high",
  confidence: "exact",
  location: { path: "package.json", line: 1 },
  sources: [{ title: "Notice", url: "https://example.com/notice" }],
  usages: [usage("a.js", "one"), usage("a.js", "one"), usage("b.js", "two")],
};

function receipts(passing: number, total: number): PublicReceipt[] {
  const found = { id: "f", rule: "example.rule", title: "Example", severity: "high" as const, path: "a.js" };
  return Array.from({ length: total }, (_, index) => {
    const passed = index < passing;
    return {
      url: `https://example.com/${index}`,
      result: {
        schemaVersion: "offing.verify-result.v1",
        before: { commit: String(index).padStart(40, "a") },
        after: { commit: String(index).padStart(40, "b") },
        counts: { resolved: passed ? 1 : 0, remaining: passed ? 0 : 1, introduced: 0 },
        resolved: passed ? [found] : [],
        remaining: passed ? [] : [found],
        introduced: [],
      },
    } as unknown as PublicReceipt;
  });
}

test("the range follows the documented method", () => {
  // 3 files (with the lockfile: 4) + 3 sites at 0.25, 2 symbols, 1 for review.
  const effort = estimateEffort(finding, ["package.json", "package-lock.json", "a.js", "b.js"]);
  assert.equal(effort.affectedFiles, 4);
  assert.deepEqual([effort.lowHours, effort.likelyHours, effort.highHours], [2.5, 5, 9.5]);
});

test("enough receipts move the high end and nothing else", () => {
  const good = estimateEffort(finding, [], receipts(10, 10));
  const bad = estimateEffort(finding, [], receipts(0, 10));
  assert.equal(good.likelyHours, bad.likelyHours);
  assert.ok(good.highHours < bad.highHours);
});

test("a codemod is counted only for rules it can repair", () => {
  const codemod = (ruleId: string) => estimateEffort({ ...finding, ruleId }, []).reasons[2]?.detail;
  assert.equal(codemod("npm.package.no-such-package"), "no codemod");
  assert.match(codemod("go.runtime.eol-1-20") ?? "", /^a codemod covers/);
});

test("every reason has a section on the linked method page", async () => {
  const page = await readFile(resolve("docs/EFFORT.md"), "utf8");
  const effort = estimateEffort(finding, []);
  assert.equal(effort.methodUrl, "https://velella.sh/offing/EFFORT/");
  for (const reason of effort.reasons) {
    assert.ok(page.includes(`\n## ${reason.factor}\n`), reason.factor);
  }
});

test("the sample repository has a fixed range in every output", async () => {
  const demo = await scanDemo();
  const plan = buildPlan(demo);
  const ranges = plan.items.map(({ effort }) => [effort?.lowHours, effort?.likelyHours, effort?.highHours]);
  assert.deepEqual(ranges, [
    [0.5, 1, 2.5],
    [0.5, 1, 2.5],
    [0.5, 1, 2.5],
    [0.5, 1, 2.5],
    [2, 4, 8],
  ]);
  assert.match(renderPlanText(plan), /Effort: .* hours, likely /);

  const directory = resolve("examples/demo");
  const { result } = await runScanRequest({ root: directory, engine: { noCache: true } });
  assert.ok(result.findings.length > 0);
  assert.ok(result.findings.every(({ effort }) => effort !== undefined));
  assert.match(renderText(result), /Effort: /);
  assert.match(renderSarif(result), /"offingEffort"/);
});
