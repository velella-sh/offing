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
  findings: { introduced: string[]; existing: string[]; resolved: string[] };
}
