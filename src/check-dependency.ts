import { createEbb, type CheckMatch, type EbbInstance } from "@velella/ebb";
import { severityValues } from "./domain.js";
import { bundledRules, getActiveData, loadDataFile } from "./ebb-data.js";
import { dataInfoFrom } from "@velella/ebb/data-status";
import { recordCheck } from "./usage-log.js";
import { CHECK_SCHEMA_VERSION } from "./check-dependency-types.js";
import type { CheckStatus, DependencyCheck, DependencyFinding } from "./check-dependency-types.js";
import { parsePurl, PurlError, purlIdentity } from "@velella/ebb/purl";
import { required } from "./required.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { VersError } from "@velella/ebb/vers";
import { isSupportPhaseMilestone, reportLifecycleEvent } from "./lifecycle-event.js";
import { OffingError } from "./offing-error.js";

export { CHECK_SCHEMA_VERSION };
export type { CheckStatus, DependencyCheck, DependencyFinding };

/** Thrown when the input cannot be checked, such as an invalid PURL or version. */
export class CheckDependencyError extends OffingError {
  constructor(message: string) {
    super("invalid-purl", message);
    this.name = "CheckDependencyError";
  }
}

/** A package to look up, named by PURL and optionally pinned to one version. */
export interface CheckDependencyInput {
  /** A PURL such as `pkg:npm/request` or `pkg:npm/request@2.88.2`. */
  purl: string;
  /** An exact version; overrides a version written in the PURL. */
  version?: string;
}

const severityRank = new Map(severityValues.map((severity, index) => [severity, index]));

function toFinding(rule: RegistryV2Rule, match?: CheckMatch): DependencyFinding {
  const deadline = match ? match.date : rule.deadline;
  return {
    ruleId: rule.id,
    ecosystem: rule.ecosystem,
    event: reportLifecycleEvent(rule.event),
    severity: rule.severity,
    title: rule.title,
    summary: rule.summary,
    ...(rule.replacement ? { replacement: rule.replacement } : {}),
    ...(deadline ? { deadline } : {}),
    affectedVersions: rule.vers,
    sources: match?.sources ?? rule.sources,
    ...(rule.migration ? { migration: rule.migration } : {}),
  };
}

function bySeverity(left: DependencyFinding, right: DependencyFinding): number {
  return (
    (severityRank.get(right.severity) ?? 0) - (severityRank.get(left.severity) ?? 0) ||
    (left.ruleId < right.ruleId ? -1 : left.ruleId > right.ruleId ? 1 : 0)
  );
}

function summarize(
  status: CheckStatus,
  purl: string,
  version: string | undefined,
  findings: DependencyFinding[],
): string {
  const subject = version ? `${purl}@${version}` : purl;
  switch (status) {
    // An "affected" status is only set together with the rules that matched, so the first finding is there.
    case "affected": {
      const top = required(findings[0], "matching finding");
      return `${subject}: ${top.title}. ${top.summary}${top.replacement ? ` Replacement: ${top.replacement}.` : ""}`;
    }
    case "version-dependent":
      return `${subject}: ${findings.length === 1 ? "a lifecycle rule applies" : `${findings.length} lifecycle rules apply`} to some versions (${findings.map((finding) => finding.affectedVersions).join(", ")}). Check again with a version.`;
    case "not-affected":
      return `${subject}: Offing has rules for this package, and none applies to this version.`;
    case "no-data":
      return `${subject}: Offing has no lifecycle rule for this package. That does not mean it is safe.`;
  }
}

type DependencyChecker = (input: CheckDependencyInput) => DependencyCheck;

const checkers = new WeakMap<readonly RegistryV2Rule[], DependencyChecker>();

/** Scope Ebb to the caller's registries and preserve Offing's package report categories. */
export function createDependencyChecker(rules: readonly RegistryV2Rule[]): DependencyChecker {
  const existing = checkers.get(rules);
  if (existing) return existing;
  // Support-phase milestones alone do not contribute to Offing's out-of-support gates.
  const eligible = rules.filter(({ event }) => !isSupportPhaseMilestone(event));
  // Ebb 0.2.2 caches compiled ranges on its input objects. Keep that cache off caller-owned rules.
  const ebb = createEbb({ ecosystems: [structuredClone(eligible)] });
  const check: DependencyChecker = ({ purl, version }) => {
    const parsed = parseCheckPurl(purl);
    return reportCheck(ebb, purlIdentity(parsed), (version ?? parsed.version) || undefined);
  };
  checkers.set(rules, check);
  return check;
}

function reportCheck(ebb: EbbInstance, purl: string, version: string | undefined): DependencyCheck {
  const result = evaluate(ebb, purl, version);
  const status = reportStatus(ebb, purl, result.status);
  const matches = new Map(result.matches.map((match) => [match.ruleId, match]));
  const candidates = new Set("candidateRuleIds" in result ? result.candidateRuleIds : []);
  const findings =
    matches.size || candidates.size
      ? ebb
          .rulesFor(purl)
          .filter(({ id }) => matches.has(id) || candidates.has(id))
          .map((rule) => toFinding(rule, matches.get(rule.id)))
          .sort(bySeverity)
      : [];
  return {
    schemaVersion: CHECK_SCHEMA_VERSION,
    purl,
    ...(version === undefined ? {} : { version }),
    status,
    findings,
    ...(findings[0] ? { severity: findings[0].severity } : {}),
    message: summarize(status, purl, version, findings),
  };
}

function evaluate(ebb: EbbInstance, purl: string, version: string | undefined): ReturnType<EbbInstance["check"]> {
  try {
    return ebb.check(purl, version);
  } catch (error) {
    if (!(error instanceof VersError)) throw error;
    const unversioned = ebb.check(purl);
    if (unversioned.status === "no-data") return unversioned;
    throw new CheckDependencyError(`"${version}" is not a valid version for ${purl}: ${error.message}`);
  }
}

function reportStatus(ebb: EbbInstance, purl: string, status: ReturnType<EbbInstance["check"]>["status"]): CheckStatus {
  if (status === "ok") return ebb.check(purl).status === "no-data" ? "no-data" : "not-affected";
  return status === "no-data" || status === "version-dependent" ? status : "affected";
}

/** Parses the PURL for the report and keeps the existing invalid-PURL diagnostic. */
function parseCheckPurl(purl: string): ReturnType<typeof parsePurl> {
  try {
    return parsePurl(purl);
  } catch (error) {
    if (error instanceof PurlError) throw new CheckDependencyError(error.message);
    throw error;
  }
}

const SYSTEM_REGISTRIES = ["nodejs", "python", "go", "java", "dotnet", "terraform"] as const;

/** The rules for the runtimes and tools installed on a machine, which `check` itself does not look up. */
export async function systemToolRules(): Promise<RegistryV2Rule[]> {
  const rules: RegistryV2Rule[] = [];
  for (const name of SYSTEM_REGISTRIES) {
    rules.push(...validateRegistryV2(await loadDataFile(`registry/${name}.json`)).rules);
  }
  return rules;
}

/**
 * Checks a single package (and optionally one version) against Offing's bundled lifecycle rules,
 * without scanning a repository. Deterministic and offline.
 */
export async function checkDependency(input: CheckDependencyInput | string): Promise<DependencyCheck> {
  const rules = await bundledRules();
  const check = createDependencyChecker(rules)(typeof input === "string" ? { purl: input } : input);
  const result = { ...check, data: dataInfoFrom(await getActiveData()) };
  await recordCheck(result);
  return result;
}
