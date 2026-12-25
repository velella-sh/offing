import type { Effort, Severity } from "./domain.js";

/** One migration task in a plan. */
export interface PlanItem {
  id: string;
  findingId: string;
  title: string;
  severity: Severity;
  /** Repository-relative paths this task edits, sorted and de-duplicated. */
  touches: string[];
  /** Suggested branch name for the task. */
  branch: string;
  /** Zero-based index of the wave that contains this item. */
  wave: number;
  effort?: Effort;
}

/** Items that can run at the same time because no two of them touch the same file. */
export interface Wave {
  /** Zero-based position of the wave; waves run in ascending order. */
  index: number;
  itemIds: string[];
}

export interface PlanSummary {
  items: number;
  waves: number;
  bySeverity: Record<Severity, number>;
}

/** Where a pinned runtime should move before its release line ends, and how to get there. */
export interface PlanUpgrade {
  runtime: string;
  /** The version as the repository pins it, and the file that pins it. */
  current: string;
  file: string;
  /** The day support for the current line ends. */
  deadline: string;
  target?: string;
  /** Exclusive day the target's documented support ends. */
  supportedUntil?: string;
  /** Versions to move through, ending at the target; empty when no route is known. */
  path: string[];
  /** False when evidence is missing: the target and path are then not proven to be the best. */
  complete: boolean;
  reason: string;
  /** Source URLs behind the deadline and the target. */
  evidence: string[];
}

/** A migration plan: independent waves of tasks, plus the tasks themselves. */
export interface Plan {
  schema: "offing.plan.v1";
  waves: Wave[];
  items: PlanItem[];
  summary: PlanSummary;
  /** Present only when a pinned Node.js or Python line has ended or ends soon. */
  upgrades?: PlanUpgrade[];
}
