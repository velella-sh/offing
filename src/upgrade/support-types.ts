import type { CompatibilityTable, EvidenceFilter } from "@velella/ebb/compat";
import type { RegistryV2Rule } from "@velella/ebb/registry";

/** One documented support window with inclusive UTC calendar-day endpoints. */
export interface SupportOptimizerWindow {
  /** First supported UTC day (YYYY-MM-DD), inclusive. */
  readonly from: string;
  /** Last supported UTC day (YYYY-MM-DD), inclusive; null or omitted when the end is unknown. */
  readonly to?: string | null;
}

/** One component in the supplied search domain. */
export interface SupportOptimizerComponent {
  /** Canonical versionless Package URL of the component. */
  readonly purl: string;
  /** Evidenced published versions that bound the search domain. */
  readonly versions: readonly string[];
  /** Exact pinned version retained outside VERS filtering. */
  readonly pin?: string;
  /** Allowed canonical VERS range; pinned versions are retained even when outside it. */
  readonly vers?: string;
  /** Baseline version used only for the change-count tie breaker. */
  readonly current?: string;
  /** Explicit documented support windows keyed by exact version. Bounds are inclusive UTC days. */
  readonly windows?: Readonly<Record<string, readonly SupportOptimizerWindow[]>>;
  /** Versions a cited vendor source designates as long-term support. */
  readonly lts?: readonly string[];
}

/** Options for ranking compatible tuples by guaranteed support overlap. */
export interface SupportOptimizerOptions {
  /** Minimum guaranteed future support days required for the best tuple. */
  readonly minDays: number;
  /** Components and published versions that bound the search domain. */
  readonly components: readonly SupportOptimizerComponent[];
  /** Reference UTC day (YYYY-MM-DD); defaults to today's UTC day. */
  readonly asOf?: string;
  /** When true, only vendor-designated LTS candidates are admissible. Defaults to false. */
  readonly ltsOnly?: boolean;
  /** Maximum search states to visit before returning complete: false. Defaults to 10000. */
  readonly maxStates?: number;
  /** Custom lifecycle rules instead of the active data, for fixed-input evaluation. */
  readonly rules?: readonly RegistryV2Rule[];
  /** Custom compatibility tables instead of the bundled tables. */
  readonly tables?: readonly CompatibilityTable[];
  /** Compatibility evidence filter. Defaults to all kinds with documented precedence. */
  readonly evidence?: EvidenceFilter;
  /** Compatibility assertion scope. Defaults to runtime; `*` includes every scope. */
  readonly scope?: string;
  /** Observation cutoff UTC day (YYYY-MM-DD). When omitted, no observation cutoff is applied. */
  readonly observedAt?: string;
}

/** Reason a supplied candidate version could not enter the ranked search. */
export type SupportOptimizerUnknownReason =
  | "pin-not-published"
  | "outside-vers"
  | "invalid-version"
  | "lts-filtered"
  | "not-yet-supported"
  | "support-ended"
  | "no-active-window"
  | "unknown-release-line"
  | "unknown-end-date"
  | "no-support-window"
  | "missing-row"
  | "no-admissible-counterpart";

/** One excluded candidate and the reason it was retained as unknown. */
export interface SupportOptimizerUnknown {
  /** Canonical versionless Package URL of the candidate component. */
  readonly purl: string;
  /** Excluded candidate version. */
  readonly version: string;
  /** Machine-readable exclusion reason. */
  readonly reason: SupportOptimizerUnknownReason;
  /** Human-readable explanation of the exclusion. */
  readonly detail: string;
}

/** Kind of compatibility conflict found while pruning or validating candidates. */
export type SupportOptimizerConflictKind = "missing-row" | "missing-counterpart" | "contradictory-row";

/** One compatibility row conflict that removed a candidate or blocked a tuple. */
export interface SupportOptimizerConflict {
  /** Canonical versionless Package URL of the subject candidate. */
  readonly purl: string;
  /** Subject candidate version. */
  readonly version: string;
  /** Whether the row, counterpart or range evidence is missing or contradictory. */
  readonly kind: SupportOptimizerConflictKind;
  /** Related required component PURL, when the conflict names one. */
  readonly relatedPurl: string | null;
  /** Human-readable explanation of the conflicting constraint. */
  readonly detail: string;
}

/** One component version in a ranked tuple. */
export interface SupportOptimizerSelection {
  /** Canonical versionless Package URL. */
  readonly purl: string;
  /** Selected published version. */
  readonly version: string;
}

/** Component whose documented support ends first in the joint window. */
export interface SupportOptimizerLimitingComponent {
  /** Canonical versionless Package URL of the limiting component. */
  readonly purl: string;
  /** Selected version of the limiting component. */
  readonly version: string;
  /** Exclusive UTC day the guaranteed joint support ends. */
  readonly end: string;
}

/** One compatible tuple ranked by guaranteed continuous support. */
export interface SupportOptimizerTuple {
  /** One-based deterministic rank among returned tuples. */
  readonly rank: number;
  /** Canonical identity joining sorted `purl@version` selections with commas. */
  readonly identity: string;
  /** Selected component versions ordered by canonical PURL. */
  readonly versions: readonly SupportOptimizerSelection[];
  /** Whole UTC days from the evaluation day to the exclusive end of the joint window. */
  readonly guaranteedDays: number;
  /** Continuous half-open joint support window containing the evaluation day. */
  readonly window: {
    /** Inclusive UTC day the joint segment starts. */
    readonly start: string;
    /** Exclusive UTC day the joint segment ends. */
    readonly end: string;
  };
  /** First component whose documented support ends at the joint window end. */
  readonly limitingComponent: SupportOptimizerLimitingComponent;
  /** Number of selected component versions designated vendor LTS. */
  readonly ltsCount: number;
  /** Number of components whose selection differs from the supplied current version. */
  readonly changeCount: number;
}

/** Offline result ranking compatible version tuples by guaranteed shared support. */
export interface SupportOptimizerResult {
  /** Wire identifier of the support-optimizer profile. */
  readonly schemaVersion: "offing.support-optimizer.v1";
  /** Normalized query and limits used for this evaluation. */
  readonly query: {
    /** Evaluation UTC day (YYYY-MM-DD). */
    readonly asOf: string;
    /** Minimum guaranteed future support days. */
    readonly minDays: number;
    /** Whether only vendor LTS candidates were admitted. */
    readonly ltsOnly: boolean;
    /** Maximum search states permitted. */
    readonly maxStates: number;
    /** Compatibility evidence filter requested. */
    readonly evidence: EvidenceFilter;
    /** Compatibility assertion scope requested. */
    readonly scope: string;
    /** Observation cutoff UTC day used for evidence, or null when no cutoff was applied. */
    readonly observedAt: string | null;
    /** Normalized search domain in caller order. */
    readonly components: readonly {
      /** Canonical versionless Package URL. */
      readonly purl: string;
      /** Published versions supplied in the domain. */
      readonly versions: readonly string[];
      /** Pinned version, or null. */
      readonly pin: string | null;
      /** Allowed VERS range, or null. */
      readonly vers: string | null;
      /** Baseline current version for change counting, or null. */
      readonly current: string | null;
    }[];
  };
  /** Feasible when a tuple meets minDays, infeasible when proven none does, unknown when incomplete. */
  readonly status: "feasible" | "infeasible" | "unknown";
  /** Human-readable summary of the result. */
  readonly reason: string;
  /** True only when search and evidence establish optimality over the supplied domain. */
  readonly complete: boolean;
  /** Highest-ranked tuple meeting minDays, or null. */
  readonly best: SupportOptimizerTuple | null;
  /** Compatible tuples with known continuous support, ranked deterministically. */
  readonly ranked: readonly SupportOptimizerTuple[];
  /** Candidate versions excluded from search with retained reasons. */
  readonly unknown: readonly SupportOptimizerUnknown[];
  /** Compatibility row conflicts found during candidate pruning. */
  readonly conflicts: readonly SupportOptimizerConflict[];
  /** Search states visited before completion or exhaustion. */
  readonly visitedStates: number;
}
