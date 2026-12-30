import type { ScanResult } from "../../src/domain.js";
import type { FixPlan, Fixer } from "../../src/fix/types.js";
import { compareTargetOutcomes } from "../../src/fix-outcome-verification/outcomes.js";
import { recordFixTargets } from "../../src/fix-outcome-verification/targets.js";

export function targetMetric(before: ScanResult, after: ScanResult, plan: FixPlan, available?: readonly Fixer[]) {
  const targets = recordFixTargets(before.findings, plan, available);
  const counts = compareTargetOutcomes(targets, before.findings, after.findings);
  const scorable =
    targets.length > 0 &&
    counts.unknown === 0 &&
    before.diagnostics.length === 0 &&
    after.diagnostics.length === 0 &&
    !before.coverage?.truncated &&
    !after.coverage?.truncated &&
    before.data?.version === after.data?.version;
  return { ...counts, scorable, resolvedAll: scorable ? counts.remaining === 0 : null };
}
