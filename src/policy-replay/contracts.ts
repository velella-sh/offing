import type { CiGatePolicy } from "../ci-gate/contracts.js";

export type ReplaySelection =
  | { kind: "local"; tip: string; last: number }
  | { kind: "remote"; provider: "github" | "gitlab"; repository: string; last: number };

export interface ReplayRevisions {
  /** Full commit object IDs, resolved before evaluating the sample. */
  base: string;
  head: string;
}

export type ReplayUnit = { kind: "commit"; head: string } | { kind: "pull-request" | "merge-request"; number: number };

export type ReplaySample =
  | { id: string; unit: ReplayUnit; state: "ready"; revisions: ReplayRevisions }
  | {
      id: string;
      unit: ReplayUnit;
      state: "unknown";
      reason: "root-commit" | "missing-history" | "missing-base" | "missing-head";
    }
  | { id: string; unit: ReplayUnit; state: "excluded"; reason: "duplicate-request" };

export type ReplayPolicy = CiGatePolicy;

export interface ReplayProvenance {
  evaluatedAt: string;
  engineVersion: string;
  ebbDataVersion: string;
  scanConfigDigest: string;
  baselineDigest?: string;
  policyDigest?: string;
  selection: ReplaySelection;
}

export interface ReplayPolicyCount {
  policy: ReplayPolicy;
  blocked: number;
}

export interface ReplayCounts {
  evaluated: number;
  unknown: number;
  excluded: number;
  noData: number;
  unsupported: number;
  errors: number;
  pending: number;
  policies: readonly ReplayPolicyCount[];
}

export interface ReplayTiming {
  scanned: number;
  cacheHits: number;
  medianMs: number | null;
  p95Ms: number | null;
  runner: { platform: string; arch: string; node: string };
}

export interface ReplayBenchmark {
  provenance: ReplayProvenance;
  counts: ReplayCounts;
  timing: ReplayTiming;
  stopReason: "complete" | "time-budget";
}

/** The proposal owns its artifact format and can omit evidence when no replay was supplied. */
export interface ReplayProposalEvidence {
  replayBenchmark?: ReplayBenchmark;
}
