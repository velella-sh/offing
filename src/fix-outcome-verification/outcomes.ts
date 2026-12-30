import type { Finding } from "../domain.js";
import { outcomeKey, type FixTarget } from "./targets.js";

export interface TargetOutcomes {
  resolved: number;
  remaining: number;
  unknown: number;
  introduced: number;
  unrelated: number;
}

export function findingCounts(findings: readonly Finding[]): Map<string, number> {
  const counts = new Map<string, number>();
  for (const finding of findings) {
    const key = outcomeKey(finding);
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  return counts;
}

export function compareTargetOutcomes(
  targets: readonly FixTarget[],
  before: readonly Finding[],
  after: readonly Finding[],
): TargetOutcomes {
  const initial = findingCounts(before);
  const result = findingCounts(after);
  const targetKeys = new Set(targets.map(({ key }) => key));
  const counts = { resolved: 0, remaining: 0, unknown: 0, introduced: 0, unrelated: 0 };
  for (const { key, ambiguous } of targets) {
    const matches = result.get(key) ?? 0;
    if (matches > 1 || (ambiguous && matches > 0)) counts.unknown++;
    else if (matches === 1) counts.remaining++;
    else counts.resolved++;
  }
  for (const [key, count] of result) {
    const earlier = initial.get(key) ?? 0;
    counts.introduced += Math.max(0, count - earlier);
    if (!targetKeys.has(key)) counts.unrelated += Math.min(count, earlier);
  }
  return counts;
}
