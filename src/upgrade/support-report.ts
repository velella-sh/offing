// Sorts the collected evidence and states how far the answer can be trusted.
import { compareText } from "./engine-util.js";
import type {
  SupportOptimizerConflict,
  SupportOptimizerResult,
  SupportOptimizerTuple,
  SupportOptimizerUnknown,
  SupportOptimizerUnknownReason,
} from "./support-optimizer.js";

const EVIDENCE_GAP_REASONS: ReadonlySet<SupportOptimizerUnknownReason> = new Set([
  "unknown-release-line",
  "unknown-end-date",
  "no-support-window",
  "missing-row",
]);

/** Removes repeats and sorts by the key fields, in order. */
function distinct<T>(entries: readonly T[], fields: (entry: T) => readonly string[]): T[] {
  const byKey = new Map(entries.map((entry) => [fields(entry).join("\u0000"), entry]));
  return [...byKey.values()].sort((left, right) => {
    const other = fields(right);
    return fields(left).reduce((order, field, index) => order || compareText(field, other[index] ?? ""), 0);
  });
}

export function sortUnknown(entries: readonly SupportOptimizerUnknown[]): SupportOptimizerUnknown[] {
  return distinct(entries, (entry) => [entry.purl, entry.version, entry.reason, entry.detail]);
}

export function sortConflicts(entries: readonly SupportOptimizerConflict[]): SupportOptimizerConflict[] {
  return distinct(entries, (entry) => [entry.purl, entry.version, entry.kind, entry.relatedPurl ?? "", entry.detail]);
}

export function evidenceIncomplete(
  unknown: readonly SupportOptimizerUnknown[],
  conflicts: readonly SupportOptimizerConflict[],
): boolean {
  return (
    unknown.some((entry) => EVIDENCE_GAP_REASONS.has(entry.reason)) ||
    conflicts.some((entry) => entry.kind === "missing-row" || entry.kind === "missing-counterpart")
  );
}

export interface Verdict {
  readonly asOf: string;
  readonly minDays: number;
  readonly maxStates: number;
  readonly best: SupportOptimizerTuple | null;
  readonly top: SupportOptimizerTuple | undefined;
  readonly exhausted: boolean;
  readonly incomplete: boolean;
}

export function statusOf(verdict: Verdict): SupportOptimizerResult["status"] {
  if (verdict.best) return "feasible";
  return verdict.exhausted || verdict.incomplete ? "unknown" : "infeasible";
}

function foundReason({ asOf, maxStates, exhausted, incomplete }: Verdict, days: number): string {
  if (exhausted) {
    return `Search stopped after ${maxStates} visited states; best found tuple guarantees ${days} days but optimality is not proven.`;
  }
  const best = `Best tuple guarantees ${days} continuous support days from ${asOf}`;
  return incomplete ? `${best}, but evidence gaps preclude an optimality guarantee.` : `${best}.`;
}

export function reasonOf(verdict: Verdict): string {
  const { asOf, minDays, maxStates, best, top } = verdict;
  if (best) return foundReason(verdict, best.guaranteedDays);
  if (verdict.exhausted) {
    return `Search stopped after ${maxStates} visited states before finding a tuple meeting the minimum of ${minDays} days.`;
  }
  if (verdict.incomplete) {
    return `No tuple meeting the minimum of ${minDays} days was found, and evidence gaps preclude an optimality guarantee.`;
  }
  if (top) {
    return `No complete tuple provides at least ${minDays} guaranteed days; the best overlap is ${top.guaranteedDays} days.`;
  }
  return `No complete compatible tuple has documented support on ${asOf}.`;
}
