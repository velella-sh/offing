// The hour range for one finding. The method is public (docs/EFFORT.md); change both together.
import { t } from "./i18n.js";
import type { Effort, EffortReason, Finding, ScanResult } from "./domain.js";
import { fixers } from "./fix/registry.generated.js";
import { migrationSignal } from "./merge-confidence.js";
import { touchSet } from "./plan-touch-set.js";
import { PUBLIC_RECEIPTS, type PublicReceipt } from "./public-receipts.js";

const METHOD_URL = "https://velella.sh/offing/EFFORT/";

const reason = (factor: EffortReason["factor"], detail: string): EffortReason => ({ factor, detail });

const count = (total: number, noun: string): string => `${total} ${noun}${total === 1 ? "" : "s"}`;

/** Half-hour steps, never less than half an hour. */
const hours = (value: number): number => Math.max(0.5, Math.round(value * 2) / 2);

function receiptEvidence(ruleId: string, receipts: readonly PublicReceipt[]) {
  const { rate, total, passed, minimum } = migrationSignal(ruleId, receipts);
  if (rate === null) {
    return { spread: 2, detail: `${count(total, "published receipt")} for this rule; ${minimum} are needed` };
  }
  const spread = rate >= 0.8 ? 1.5 : rate < 0.5 ? 3 : 2;
  return { spread, detail: `${passed} of ${total} published receipts for this rule passed` };
}

/** `repositoryFiles` lets the touch set include lockfiles; `receipts` is a parameter for tests. */
export function estimateEffort(
  finding: Finding,
  repositoryFiles: readonly string[],
  receipts: readonly PublicReceipt[] = PUBLIC_RECEIPTS,
): Effort {
  const files = touchSet(finding, { files: repositoryFiles });
  const sites = finding.usages?.length ?? 0;
  const apis = new Set((finding.usages ?? []).map((usage) => usage.symbol)).size;
  const codemod = fixers.some((fixer) => fixer.covers?.(finding));
  const evidence = receiptEvidence(finding.ruleId, receipts);
  const likely = 1 + apis + (files.length + sites) * (codemod ? 0.125 : 0.25);
  return {
    lowHours: hours(likely / 2),
    likelyHours: hours(likely),
    highHours: hours(likely * evidence.spread),
    affectedFiles: files.length,
    reasons: [
      reason("affected-files", `${count(files.length, "affected file")}`),
      reason("breaking-apis", `${count(apis, "breaking API")} at ${count(sites, "call site")}`),
      reason("codemod", codemod ? "a codemod covers this rule and may still refuse a site" : "no codemod"),
      reason("receipts", evidence.detail),
    ],
    methodUrl: METHOD_URL,
  };
}

/** The scan with an estimate on every finding. */
export function withEffort(result: ScanResult): ScanResult {
  const files = result.coverage?.filesRead ?? [];
  return { ...result, findings: result.findings.map((f) => ({ ...f, effort: estimateEffort(f, files) })) };
}

export const effortRange = ({ lowHours, likelyHours, highHours }: Effort): string =>
  t("{low} to {high} hours, likely {likely}", { low: lowHours, high: highHours, likely: likelyHours });

/** The text reports' lines: the range, then its reasons and the method they come from. */
export function effortLines(effort: Effort): string[] {
  return [
    t("Effort: {range}", { range: effortRange(effort) }),
    `  ${t("because: {reasons}", { reasons: effort.reasons.map((entry) => entry.detail).join("; ") })} (${effort.methodUrl})`,
  ];
}
