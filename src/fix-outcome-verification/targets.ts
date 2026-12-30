import type { Finding } from "../domain.js";
import { fixers } from "../fix/registry.generated.js";
import type { FixPlan, Fixer } from "../fix/types.js";

export interface FixTarget {
  readonly ruleId: string;
  readonly path: string;
  readonly line: number;
  readonly anchor: string;
  readonly key: string;
  readonly reason: "planned-edit";
  readonly ambiguous: boolean;
}

// Detector, rule and semantic subject survive a move and a version change within the same risk.
export function outcomeKey(finding: Finding): string {
  const { path, jsonPointer } = finding.location;
  return JSON.stringify([finding.detector, finding.ruleId, path, jsonPointer, finding.title, finding.dependencyPath]);
}

function deletedLines(diff: string): Map<number, string> {
  const lines = new Map<number, string>();
  let oldLine: number | undefined;
  for (const row of diff.split("\n")) {
    const hunk = /^@@ -(\d+)(?:,\d+)? \+/.exec(row);
    if (hunk) oldLine = Number(hunk[1]);
    else if (oldLine !== undefined && row.startsWith("-")) lines.set(oldLine++, row.slice(1).trim());
    else if (oldLine !== undefined && row.startsWith(" ")) oldLine++;
  }
  return lines;
}

interface PlannedLine {
  anchor: string;
  covers: NonNullable<Fixer["covers"]>;
}

function plannedLines(plan: FixPlan, available: readonly Fixer[]) {
  const editors = new Map(available.filter((fixer) => fixer.covers !== undefined).map((fixer) => [fixer.id, fixer]));
  const edits = new Map<string, Map<number, PlannedLine[]>>();
  for (const patch of plan.patches) {
    const fixer = editors.get(patch.fixer);
    if (!fixer) continue;
    const covers = (finding: Finding) => fixer.covers?.(finding) === true;
    const positions = edits.get(patch.path) ?? new Map<number, PlannedLine[]>();
    for (const [line, anchor] of deletedLines(patch.diff)) {
      positions.set(line, [...(positions.get(line) ?? []), { anchor, covers }]);
    }
    edits.set(patch.path, positions);
  }
  return edits;
}

export function recordFixTargets(
  findings: readonly Finding[],
  plan: FixPlan,
  available: readonly Fixer[] = fixers,
): readonly FixTarget[] {
  const edits = plannedLines(plan, available);
  const refusals = new Set(plan.refusals.map(({ findingId }) => findingId));
  const counts = new Map<string, number>();
  for (const finding of findings) {
    const key = outcomeKey(finding);
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  const targets = findings.flatMap((finding): FixTarget[] => {
    const { path, line } = finding.location;
    if (line === undefined || refusals.has(finding.id)) return [];
    const anchor = edits
      .get(path)
      ?.get(line)
      ?.find(({ covers }) => covers(finding))?.anchor;
    if (!anchor) return [];
    const key = outcomeKey(finding);
    return [
      Object.freeze({
        ruleId: finding.ruleId,
        path,
        line,
        anchor,
        key,
        reason: "planned-edit",
        ambiguous: (counts.get(key) ?? 0) > 1,
      }),
    ];
  });
  return Object.freeze(
    targets.sort((a, b) => a.path.localeCompare(b.path) || a.line - b.line || a.key.localeCompare(b.key)),
  );
}
