import type { ReviewedUpgrade, UpgradeEvidence } from "../upgrade-completeness/review.js";
import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";
import { evidenceRef, scopeKey } from "../upgrade-completeness/scope.js";

export interface WorkflowDivergence {
  kind: "introduced" | "remaining";
  identity: string;
  expected: string;
  observed: string;
  occurrence: UpgradeOccurrence;
}

function fromReview(group: ReviewedUpgrade, entry: UpgradeEvidence): WorkflowDivergence | undefined {
  if (entry.decision.status !== "remaining") return undefined;
  return {
    kind: entry.base ? "remaining" : "introduced",
    identity: group.identity,
    expected: group.to,
    observed: group.from,
    occurrence: entry.head,
  };
}

function inScope(input: readonly UpgradeOccurrence[]): Map<string, UpgradeOccurrence[]> {
  const result = new Map<string, UpgradeOccurrence[]>();
  for (const entry of input) {
    if (entry.ecosystem !== "actions" || entry.exception || entry.unresolved) continue;
    const key = scopeKey(entry);
    const group = result.get(key);
    if (group) group.push(entry);
    else result.set(key, [entry]);
  }
  return result;
}

function introduced(base: readonly UpgradeOccurrence[], head: readonly UpgradeOccurrence[]): WorkflowDivergence[] {
  const before = inScope(base);
  const after = inScope(head);
  const findings: WorkflowDivergence[] = [];
  for (const [key, entries] of after) {
    const previous = before.get(key);
    if (!previous?.length || entries.length < 2) continue;
    const uniformEvidence = [...previous, ...entries].every(
      (entry) => (entry.effective === undefined) === (previous[0]?.effective === undefined),
    );
    if (!uniformEvidence) continue;
    const expected = new Set(previous.map(evidenceRef));
    if (expected.size !== 1) continue;
    const [target] = expected;
    if (!target || !entries.some((entry) => evidenceRef(entry) === target)) continue;
    const outliers = entries.filter((entry) => evidenceRef(entry) !== target);
    if (outliers.length >= entries.length - outliers.length) continue;
    for (const occurrence of outliers) {
      findings.push({
        kind: "introduced",
        identity: occurrence.identity,
        expected: target,
        observed: evidenceRef(occurrence),
        occurrence,
      });
    }
  }
  return findings;
}

export function compareWorkflowVersions(
  base: readonly UpgradeOccurrence[],
  head: readonly UpgradeOccurrence[],
  upgrades: readonly ReviewedUpgrade[],
): WorkflowDivergence[] {
  const changed = upgrades.filter((group) => group.ecosystem === "actions");
  const newDivergence = introduced(base, head);
  const scopesWithOutliers = new Set(newDivergence.map(({ occurrence }) => scopeKey(occurrence)));
  const relevant = changed.filter((group) => !scopesWithOutliers.has(scopeKey(group)));
  const reviewed = relevant.flatMap((group) => group.evidence.flatMap((entry) => fromReview(group, entry) ?? []));
  return [...reviewed, ...newDivergence];
}
