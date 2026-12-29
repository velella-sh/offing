import { evaluateBaseline, findingFingerprint, type Baseline } from "../baseline.js";
import { applyIgnore, type OffingConfig } from "../config.js";
import { compareFindings } from "../diff.js";
import type { Finding, LifecyclePolicy, ScanResult } from "../domain.js";
import { fixers, planFixReport } from "../fix/index.js";
import { applyRepositoryPolicy, matchingPolicyException } from "../policy.js";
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
  const scopedFindings = new Set(scoped.findings);
  const fixable = await fixableFindings(scoped);
  const describe = (finding: Finding): CiGateFinding => ({
    id: findingFingerprint(finding),
    severity: finding.severity,
    fixable: fixable.has(finding),
    eligible: scopedFindings.has(finding) && !excepted(finding, setup),
  });
  return {
    introduced: introduced.map(describe),
    existing: after.findings.filter((finding) => !added.has(finding)).map(describe),
    resolved: fixed.map(findingFingerprint),
    policyViolations: policyResult.policy?.violations.length ?? 0,
  };
}

function excepted(finding: Finding, setup: CiGateConfiguration): boolean {
  const match = matchingPolicyException(
    setup.policy?.exceptions ?? [],
    finding.detector,
    finding.ruleId,
    finding.location.path,
    setup.today,
  );
  return match !== undefined && match.expires >= setup.today;
}

async function fixableFindings(result: ScanResult): Promise<Set<Finding>> {
  const fixable = new Set<Finding>();
  if (result.findings.length === 0) return fixable;
  const { patches } = await planFixReport(result);
  const paths = new Set(patches.map(({ path }) => path));
  for (const finding of result.findings) {
    if (!paths.has(finding.location.path)) continue;
    const available = fixers.filter((fixer) => fixer.covers?.(finding) !== false);
    const individual = await planFixReport({ ...result, findings: [finding] }, available);
    if (individual.patches.length > 0) fixable.add(finding);
  }
  return fixable;
}
