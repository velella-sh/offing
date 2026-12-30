import type { CiEvent, CiProvider } from "./context.js";
import type { Severity } from "../domain.js";

export type CiGatePolicy =
  { id: string; mode: "observe" | "enforce" } | { id: string; mode: "protect"; threshold: Severity };

export interface CiGateFinding {
  id: string;
  severity: Severity;
  fixable: boolean;
  eligible: boolean;
}

export interface CiGateEvidence {
  introduced: CiGateFinding[];
  existing: CiGateFinding[];
  resolved: string[];
  policyViolations: number;
  introducedPolicyViolations?: number;
}

export type CiGateStatus = "pass" | "report-only" | "policy-fail" | "inconclusive" | "error";

export interface CiGateContext {
  scope: { base: string; head: string };
  provenance: { evaluatedAt: string; engineVersion: string; ebbDataVersion: string };
}

export interface CiGateDecision {
  schemaVersion: "offing.ci-decision.v1";
  policy: CiGatePolicy;
  status: CiGateStatus;
  exitCode: 0 | 1 | 3 | 5;
  reason: string;
  context?: CiGateContext;
  provenance?: CiGateContext["provenance"];
  policyDigest?: string;
  severityThreshold?: Severity | "none";
  event?: {
    provider: CiProvider;
    event: CiEvent;
    comparison: "commit-pair" | "full" | "unavailable";
    baseSource: "explicit" | "provider" | "none";
    headSource: "explicit" | "provider" | "checkout" | "none";
    forcePush: boolean | null;
    head?: string;
  };
  coverage?: { ecosystems: string[]; filesRead: string[]; unsupportedFiles: string[]; truncated: boolean };
  findings: { introduced: string[]; existing: string[]; resolved: string[] };
  /** Present only when incremental evaluation was asked for. `existing` covers the listed files alone. */
  incremental?: {
    mode: "incremental" | "full";
    reasons: string[];
    files?: string[];
    jobs?: { workflow: string; job: string }[];
    scopeKey?: string;
    durationMs: number;
  };
}
