import type { Finding, ScanResult } from "../src/domain.js";
import type { FixPlan } from "../src/fix/types.js";

export const path = ".github/workflows/ci.yml";
export const body =
  "name: Test\non: push\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n";
const diff = [
  `--- a/${path}`,
  `+++ b/${path}`,
  "@@ -7 +7 @@",
  "-      - uses: actions/checkout@v4",
  "+      - uses: actions/checkout@v5",
  "",
].join("\n");
export const plan: FixPlan = { patches: [{ path, diff, fixer: "github-actions-uses" }], refusals: [] };

export function finding(ruleId: string, line: number): Finding {
  return {
    id: `${ruleId}-${line}`,
    ruleId: `github-actions.${ruleId}`,
    detector: "github-actions",
    title: ruleId,
    summary: ruleId,
    severity: "high",
    confidence: "exact",
    location: { path, line },
    sources: [],
  };
}

export function evidence(findings: Finding[], root = "."): ScanResult {
  return { schemaVersion: "offing.scan.v1", root, scannedAt: "2026-12-30T00:00:00.000Z", diagnostics: [], findings };
}
