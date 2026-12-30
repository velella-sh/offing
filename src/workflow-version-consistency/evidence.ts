import { compareWorkflowVersions } from "./compare.js";
import type { ReviewedUpgrade } from "../upgrade-completeness/review.js";
import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";

export function workflowConsistencyEvidence(
  base: readonly UpgradeOccurrence[],
  head: readonly UpgradeOccurrence[],
  upgrades: readonly ReviewedUpgrade[],
) {
  return compareWorkflowVersions(base, head, upgrades).sort((left, right) => {
    const a = left.occurrence.location;
    const b = right.occurrence.location;
    return a.path < b.path ? -1 : a.path > b.path ? 1 : a.line - b.line;
  });
}
