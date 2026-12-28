import { evaluateBaseline, findingFingerprint, type Baseline } from "../baseline.js";
import { applyIgnore, type OffingConfig } from "../config.js";
import { compareFindings } from "../diff.js";
import type { Finding, LifecyclePolicy, ScanResult } from "../domain.js";
import { planFixReport } from "../fix/index.js";
import { applyRepositoryPolicy } from "../policy.js";
import type { CiGateEvidence, CiGateFinding } from "./contracts.js";

export interface CiGateConfiguration {
  config?: OffingConfig | undefined;
  policy?: LifecyclePolicy | undefined;
  baseline?: Baseline | undefined;
  today: string;
}

export async function collectCiEvidence(
  base: ScanResult,
  head: ScanResult,
  setup: CiGateConfiguration,
): Promise<CiGateEvidence> {
  const before = applyIgnore(base, setup.config?.ignore ?? []);
  const after = applyIgnore(head, setup.config?.ignore ?? []);
  const { introduced, fixed } = compareFindings(before.findings, after.findings);
  const added = new Set(introduced);
  const scoped = setup.baseline ? evaluateBaseline(after, setup.baseline, { today: setup.today }).result : after;
  const policyResult = await applyRepositoryPolicy(scoped, setup.policy, setup.today, [], {});
  const eligible = new Set(scoped.findings);
  const patches = scoped.findings.length ? (await planFixReport(scoped)).patches : [];
  const fixedPaths = new Set(patches.map((patch) => patch.path));
  const describe = (finding: Finding): CiGateFinding => ({
    id: findingFingerprint(finding),
    severity: finding.severity,
    fixable: fixedPaths.has(finding.location.path),
    eligible: eligible.has(finding),
  });
  return {
    introduced: introduced.map(describe),
    existing: after.findings.filter((finding) => !added.has(finding)).map(describe),
    resolved: fixed.map(findingFingerprint),
    policyViolations: policyResult.policy?.violations.length ?? 0,
  };
}
