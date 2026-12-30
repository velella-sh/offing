import { scopeDecision, scopeKey } from "./scope.js";
import type { ScopeDecision, UpgradeGroup, UpgradeOccurrence } from "./scope.js";

type ReviewDecision = Exclude<ScopeDecision, { status: "excluded" }>;

export interface UpgradeEvidence {
  decision: ReviewDecision;
  head: UpgradeOccurrence;
  base?: UpgradeOccurrence;
}

export interface ReviewedUpgrade extends UpgradeGroup {
  updated: number;
  remaining: number;
  unresolved: number;
  /** Reviewable result occurrences, including unknowns. Removed and excluded occurrences are outside coverage. */
  total: number;
  evidence: UpgradeEvidence[];
}

interface Match {
  head: UpgradeOccurrence;
  base: UpgradeOccurrence | undefined;
  ambiguous: boolean;
}

function order(left: string, right: string): number {
  return left < right ? -1 : Number(left > right);
}

function slots(input: readonly UpgradeOccurrence[]): Map<string, UpgradeOccurrence[]> {
  const values = new Map<string, UpgradeOccurrence[]>();
  for (const occurrence of input) {
    const key = JSON.stringify([scopeKey(occurrence), occurrence.slot]);
    const existing = values.get(key);
    if (existing) existing.push(occurrence);
    else values.set(key, [occurrence]);
  }
  return values;
}

function matches(before: readonly UpgradeOccurrence[], after: readonly UpgradeOccurrence[]): Match[] {
  const base = slots(before);
  const result = Array.from(slots(after), ([key, heads]) => {
    const previous = base.get(key) ?? [];
    const ambiguous = previous.length > 1 || heads.length > 1;
    return heads.map((head) => ({ head, base: ambiguous ? undefined : previous[0], ambiguous }));
  }).flat();
  return result.sort(
    (left, right) =>
      order(left.head.location.path, right.head.location.path) ||
      left.head.location.line - right.head.location.line ||
      order(left.head.slot, right.head.slot) ||
      order(left.head.declared, right.head.declared),
  );
}

function transition({ head, base }: Match): UpgradeGroup | undefined {
  if (!base || base.exception || base.unresolved || head.exception || head.unresolved) return undefined;
  const { ecosystem, identity, workspace } = head;
  const basis = ecosystem === "actions" && base.declared !== head.declared ? "declared" : "effective";
  const from = basis === "declared" ? base.declared : base.effective;
  const to = basis === "declared" ? head.declared : head.effective;
  if (!from || !to || from === to) return undefined;
  return { ecosystem, identity, workspace, basis, from, to };
}

function groupEvidence(group: UpgradeGroup, candidates: readonly Match[]): ReviewedUpgrade {
  const evidence: UpgradeEvidence[] = [];
  const counts = { updated: 0, remaining: 0, unresolved: 0 };
  for (const { head, base, ambiguous } of candidates) {
    const decision = scopeDecision(group, base, head, ambiguous);
    if (decision.status === "excluded") continue;
    counts[decision.status] += 1;
    evidence.push({ decision, head, ...(base ? { base } : {}) });
  }
  return { ...group, ...counts, total: evidence.length, evidence };
}

export function reviewUpgrades(before: readonly UpgradeOccurrence[], after: readonly UpgradeOccurrence[]) {
  const byScope = new Map<string, Match[]>();
  for (const match of matches(before, after)) {
    const key = scopeKey(match.head);
    const group = byScope.get(key);
    if (group) group.push(match);
    else byScope.set(key, [match]);
  }
  const groups: ReviewedUpgrade[] = [];
  for (const [, candidates] of [...byScope].sort(([left], [right]) => order(left, right))) {
    const transitions = new Map<string, UpgradeGroup>();
    for (const candidate of candidates) {
      const group = transition(candidate);
      if (group) transitions.set(JSON.stringify([group.basis, group.from, group.to]), group);
    }
    for (const [, group] of [...transitions].sort(([left], [right]) => order(left, right))) {
      groups.push(groupEvidence(group, candidates));
    }
  }
  return groups;
}

export function unmatchedEvidence(
  before: readonly UpgradeOccurrence[],
  after: readonly UpgradeOccurrence[],
  groups: readonly ReviewedUpgrade[],
): UpgradeEvidence[] {
  const covered = new Set(groups.flatMap((group) => group.evidence.map(({ head }) => head)));
  const previous = new Set(
    before.map(({ location, ...entry }) => JSON.stringify([location.path, entry.slot, entry.declared])),
  );
  return matches(before, after).flatMap(({ head, base, ambiguous }) => {
    if (head.exception || covered.has(head)) return [];
    if (previous.has(JSON.stringify([head.location.path, head.slot, head.declared]))) return [];
    const reason = ambiguous ? "ambiguous-match" : (head.unresolved ?? base?.unresolved);
    if (!reason) return [];
    return [{ head, decision: { status: "unresolved", reason }, ...(base ? { base } : {}) }];
  });
}
