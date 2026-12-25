import type { CompatibilityTable, EvidenceFilter } from "@velella/ebb/compat";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import type { SupportOptimizerWindow } from "./support-types.js";

/** A cited source behind a transition restriction, permission or compatibility row. */
export interface UpgradePathSource {
  /** Source URL. */
  readonly url: string;
  /** Source title. */
  readonly title: string;
  /** UTC day (YYYY-MM-DD) the source was read, when recorded. */
  readonly accessedAt?: string;
}

/** One component that may move during the upgrade. */
export interface UpgradePathComponent {
  /** Canonical versionless Package URL of the component. */
  readonly purl: string;
  /** Evidenced published versions that bound the search domain. */
  readonly versions: readonly string[];
  /** Explicit documented support windows keyed by exact version. Bounds are inclusive UTC days. */
  readonly windows?: Readonly<Record<string, readonly SupportOptimizerWindow[]>>;
  /** Cited vendor rule forbidding a step over a published major or minor release line. */
  readonly noSkip?: { readonly segment: "major" | "minor"; readonly source: UpgradePathSource };
}

/** Cited permission to change several components in one step. */
export interface UpgradePathSimultaneousChange {
  /** Components that may change together. */
  readonly purls: readonly string[];
  /** Source that documents the joint change. */
  readonly source: UpgradePathSource;
}

/** Options for deriving upgrade paths between two explicit states. */
export interface UpgradePathsOptions {
  /** Components that bound the search. */
  readonly components: readonly UpgradePathComponent[];
  /** Exact current version of every component, keyed by PURL. */
  readonly start: Readonly<Record<string, string>>;
  /** Versions to reach, keyed by PURL. Components left out may move forward or stay. */
  readonly target: Readonly<Record<string, string>>;
  /** Reference UTC day (YYYY-MM-DD); defaults to today's UTC day. */
  readonly asOf?: string;
  /** Joint changes with cited support. Every other step changes exactly one component. */
  readonly simultaneous?: readonly UpgradePathSimultaneousChange[];
  /** Permit entering releases without documented support on `asOf`. Defaults to false. */
  readonly allowUnsupportedIntermediates?: boolean;
  /** Maximum search states to visit. Defaults to 10000. */
  readonly maxStates?: number;
  /** Custom lifecycle rules instead of the active data. */
  readonly rules?: readonly RegistryV2Rule[];
  /** Custom compatibility tables instead of the bundled tables. */
  readonly tables?: readonly CompatibilityTable[];
  /** Compatibility evidence filter. Defaults to all kinds with documented precedence. */
  readonly evidence?: EvidenceFilter;
  /** Compatibility assertion scope. Defaults to runtime; `*` includes every scope. */
  readonly scope?: string;
  /** Observation cutoff UTC day (YYYY-MM-DD). */
  readonly observedAt?: string;
}

/** One component at one version. */
export interface UpgradePathSelection {
  /** Canonical versionless Package URL. */
  readonly purl: string;
  /** Exact version. */
  readonly version: string;
}

/** One version change inside a step. */
export interface UpgradePathChange {
  /** Canonical versionless Package URL. */
  readonly purl: string;
  /** Version before the step. */
  readonly from: string;
  /** Version after the step. */
  readonly to: string;
}

/** Evidence that permits one edge of a path. */
export interface UpgradePathEvidence {
  /** What the source establishes. */
  readonly detail: string;
  /** Cited source. */
  readonly source: UpgradePathSource;
}

/** One permitted transition between two tuples. */
export interface UpgradePathStep {
  /** Tuple before the step. */
  readonly from: readonly UpgradePathSelection[];
  /** Tuple after the step. */
  readonly to: readonly UpgradePathSelection[];
  /** Components changed by the step. */
  readonly changes: readonly UpgradePathChange[];
  /** Compatibility rows and vendor permissions behind the step. */
  readonly evidence: readonly UpgradePathEvidence[];
}

/** What a path is ranked first for. */
export type UpgradePathObjective = "shortest" | "fewest-changes";

/** One route from the start to the target. */
export interface UpgradePath {
  /** Objectives this route satisfies best. */
  readonly objectives: readonly UpgradePathObjective[];
  /** Number of steps. */
  readonly stepCount: number;
  /** Distinct components the route touches. */
  readonly changedComponents: readonly string[];
  /** Ordered transitions. */
  readonly steps: readonly UpgradePathStep[];
}

/** Why a transition was rejected. */
export type UpgradePathBlockerReason =
  | "incompatible"
  | "missing-evidence"
  | "expired"
  | "unsupported"
  | "unknown-support"
  | "jump-restricted"
  | "unpublished-target"
  | "downgrade";

/** One rejected transition, release or pair. */
export interface UpgradePathBlocker {
  /** Machine-readable reason. */
  readonly reason: UpgradePathBlockerReason;
  /** The blocking releases: a pair for compatibility and jumps, one release for support. */
  readonly pair: readonly UpgradePathSelection[];
  /** Human-readable explanation. */
  readonly detail: string;
  /** Sources behind the rejection; empty when the evidence itself is missing. */
  readonly sources: readonly UpgradePathSource[];
}

/** Offline result of an upgrade path query. */
export interface UpgradePathsResult {
  /** Wire identifier of the upgrade-paths profile. */
  readonly schemaVersion: "offing.upgrade-paths.v1";
  /** Normalized query. */
  readonly query: {
    /** Evaluation UTC day. */
    readonly asOf: string;
    /** Normalized starting tuple. */
    readonly start: readonly UpgradePathSelection[];
    /** Normalized target, possibly partial. */
    readonly target: readonly UpgradePathSelection[];
    /** Whether unsupported releases may be entered. */
    readonly allowUnsupportedIntermediates: boolean;
    /** State budget. */
    readonly maxStates: number;
    /** Compatibility evidence filter. */
    readonly evidence: EvidenceFilter;
    /** Compatibility assertion scope. */
    readonly scope: string;
    /** Observation cutoff, or null. */
    readonly observedAt: string | null;
  };
  /** Outcome of the search. */
  readonly status: "found" | "no-route" | "insufficient-evidence" | "budget-exhausted";
  /** Human-readable summary. */
  readonly reason: string;
  /** True when the search finished and no evidence gap could hide a better route. */
  readonly complete: boolean;
  /** Support state of the starting tuple, per component. */
  readonly startSupport: readonly (UpgradePathSelection & { readonly support: "supported" | "expired" | "unknown" })[];
  /** Best route per objective; one entry when both agree. */
  readonly paths: readonly UpgradePath[];
  /** Rejected transitions met during the search. */
  readonly blockers: readonly UpgradePathBlocker[];
  /** Search states visited. */
  readonly visitedStates: number;
}
