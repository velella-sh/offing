export interface UpgradeLocation {
  path: string;
  line: number;
}

export interface UpgradeOccurrence {
  ecosystem: "actions" | "node" | "python";
  identity: string;
  workspace: string;
  /** Stable within one workspace and identity, across the two snapshots. */
  slot: string;
  job?: string;
  location: UpgradeLocation;
  declared: string;
  effective?: string;
  source: "workflow" | "composite" | "manifest" | "lockfile";
  via?: readonly string[];
  lock?: UpgradeLocation & { workflow: string; edge: "direct" | "indirect" };
  exception?: "mixed-versions" | "explicit-exception";
  unresolved?: "expression" | "range" | "missing-evidence";
}

export interface UpgradeGroup {
  ecosystem: UpgradeOccurrence["ecosystem"];
  identity: string;
  workspace: string;
  basis: "declared" | "effective";
  from: string;
  to: string;
}

export type ScopeDecision =
  | { status: "updated"; reason: "matched-upgrade" }
  | { status: "remaining"; reason: "original-ref" }
  | {
      status: "unresolved";
      reason: "ambiguous-match" | "different-target" | NonNullable<UpgradeOccurrence["unresolved"]>;
    }
  | { status: "excluded"; reason: "different-scope" | "different-ref" | NonNullable<UpgradeOccurrence["exception"]> };

export function scopeKey(occurrence: Pick<UpgradeOccurrence, "ecosystem" | "identity" | "workspace">): string {
  return JSON.stringify([occurrence.ecosystem, occurrence.identity, occurrence.workspace]);
}

export function evidenceRef(occurrence: UpgradeOccurrence): string {
  return occurrence.effective ?? occurrence.declared;
}

function comparableRef(occurrence: UpgradeOccurrence | undefined, basis: UpgradeGroup["basis"]): string | undefined {
  return basis === "declared" ? occurrence?.declared : occurrence?.effective;
}

export function scopeDecision(
  group: UpgradeGroup,
  base: UpgradeOccurrence | undefined,
  head: UpgradeOccurrence,
  ambiguous: boolean,
): ScopeDecision {
  if (scopeKey(group) !== scopeKey(head)) return { status: "excluded", reason: "different-scope" };
  const exception = head.exception ?? base?.exception;
  if (exception) return { status: "excluded", reason: exception };
  if (head.unresolved) return { status: "unresolved", reason: head.unresolved };
  if (base?.unresolved) return { status: "unresolved", reason: base.unresolved };
  if (ambiguous) return { status: "unresolved", reason: "ambiguous-match" };
  const current = comparableRef(head, group.basis);
  const original = comparableRef(base, group.basis);
  if (current === undefined || (base && original === undefined)) {
    return { status: "unresolved", reason: "missing-evidence" };
  }
  if (original === group.from && current === group.to) return { status: "updated", reason: "matched-upgrade" };
  if (current === group.from) return { status: "remaining", reason: "original-ref" };
  if (original === group.from) return { status: "unresolved", reason: "different-target" };
  return { status: "excluded", reason: "different-ref" };
}
