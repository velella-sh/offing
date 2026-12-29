import { severityValues, type Severity } from "../domain.js";
import type { CiGateContext, CiGateDecision, CiGateEvidence, CiGatePolicy, CiGateStatus } from "./contracts.js";

function meetsSeverity(severity: Severity, threshold: Severity): boolean {
  return severityValues.indexOf(severity) >= severityValues.indexOf(threshold);
}

function evaluate(
  evidence: CiGateEvidence,
  policy: CiGatePolicy,
  enforceThreshold: Severity | "none",
): { status: CiGateStatus; reason: string } {
  if (policy.mode === "observe") return { status: "report-only", reason: "observe-policy" };
  if (policy.mode === "protect") {
    const blocked =
      (evidence.introducedPolicyViolations ?? 0) > 0 ||
      evidence.introduced.some(({ eligible, severity }) => eligible && meetsSeverity(severity, policy.threshold));
    return blocked
      ? { status: "policy-fail", reason: "qualifying-new-finding" }
      : { status: "pass", reason: "protect-pass" };
  }
  const scope = [...evidence.introduced, ...evidence.existing];
  const blocked =
    evidence.policyViolations > 0 ||
    (enforceThreshold !== "none" &&
      scope.some(({ eligible, severity }) => eligible && meetsSeverity(severity, enforceThreshold)));
  return blocked ? { status: "policy-fail", reason: "enforce-violation" } : { status: "pass", reason: "enforce-pass" };
}

export function evaluateCiDecision(
  evidence: CiGateEvidence | { unavailable: "inconclusive" | "error"; reason: string },
  policy: CiGatePolicy,
  enforceThreshold: Severity | "none",
  context?: CiGateContext,
): CiGateDecision {
  const valid = !("unavailable" in evidence);
  const { status, reason } = valid
    ? evaluate(evidence, policy, enforceThreshold)
    : {
        status: evidence.unavailable,
        reason: evidence.reason,
      };
  const exitCode = { pass: 0, "report-only": 0, "policy-fail": 1, inconclusive: 3, error: 5 } as const;
  return {
    schemaVersion: "offing.ci-decision.v1",
    policy,
    status,
    exitCode: exitCode[status],
    reason,
    ...(context ? { context } : {}),
    findings: {
      introduced: valid ? evidence.introduced.map(({ id }) => id) : [],
      existing: valid ? evidence.existing.map(({ id }) => id) : [],
      resolved: valid ? evidence.resolved : [],
    },
  };
}
