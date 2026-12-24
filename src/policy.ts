import { t } from "./i18n.js";
import { applyMinSupport, parseMinSupportDays } from "@velella/ebb/min-support";
import { daysBetween } from "./baseline.js";
import { matchesIgnorePattern } from "./config.js";
import type {
  Finding,
  LifecyclePolicy,
  PolicyException,
  PolicyRule,
  PolicyScope,
  PolicyViolation,
  ScanResult,
  Severity,
} from "./domain.js";
import { predictionConfidenceValues, severityValues } from "./domain.js";
import { scanSelectorMatches } from "./engine/resolve.js";
import type { RuntimePrediction } from "./predicted/forecast.js";

export type SeverityGate = Severity | "none";
export const DEFAULT_SCAN_SEVERITY: SeverityGate = "none";

export function findingsAtSeverity(findings: readonly Finding[], gate: SeverityGate): Finding[] {
  if (gate === "none") return [];
  const rank = severityValues.indexOf(gate);
  return findings.filter((finding) => severityValues.indexOf(finding.severity) >= rank);
}

export function supportWarning(result: ScanResult, days: number | undefined, today: string): ScanResult {
  return days === undefined ? result : applyMinSupport(result, days, today);
}

export function parseLookahead(input: string): number | undefined {
  const match = /^(\d+)([dwy])$/.exec(input);
  if (!match) return undefined;
  const days = Number(match[1]) * (match[2] === "w" ? 7 : match[2] === "y" ? 365 : 1);
  return parseMinSupportDays(String(days));
}

export function parseFailWithin(input: string): number | undefined {
  return parseMinSupportDays(input);
}

export function lifecycleGateRules(failOnEol: boolean, failWithin?: number): PolicyRule[] {
  const rules: PolicyRule[] = [];
  if (failOnEol) rules.push({ id: "--fail-on-eol", "after-eol": true });
  if (failWithin !== undefined) {
    rules.push({ id: "--fail-within", "after-eol": false, "days-left": failWithin });
  }
  return rules;
}

function matchesScope(scope: PolicyScope, finding: Finding): boolean {
  return (
    (scope.ecosystem === undefined || scanSelectorMatches(scope.ecosystem, finding.detector, finding.ruleId)) &&
    (scope.path === undefined || matchesIgnorePattern([scope.path], finding.location.path))
  );
}

/** Expired matches take precedence over active matches, as in the scan policy gate. */
export function matchingPolicyException(
  exceptions: readonly PolicyException[],
  detector: string,
  ruleId: string,
  path: string | undefined,
  today: string,
): PolicyException | undefined {
  const matches = exceptions.filter(
    (scope) =>
      (scope.ecosystem === undefined || scanSelectorMatches(scope.ecosystem, detector, ruleId)) &&
      (scope.path === undefined || (path !== undefined && matchesIgnorePattern([scope.path], path))),
  );
  return matches.find((match) => match.expires < today) ?? matches[0];
}

function matchesDeadline(rule: PolicyRule, deadline: string | undefined, today: string): boolean {
  const window = rule["days-left"];
  const ended = rule["after-eol"];
  if (window === undefined && ended === undefined) return true;
  if (deadline === undefined) return false;
  return (
    (window === undefined || daysBetween(today, deadline) <= window) &&
    (ended === undefined || ended === deadline <= today)
  );
}

function matchesRule(rule: PolicyRule, finding: Finding, today: string): boolean {
  return (
    matchesScope(rule, finding) &&
    matchesDeadline(rule, finding.deadline, today) &&
    (rule.severity === undefined || severityValues.indexOf(finding.severity) >= severityValues.indexOf(rule.severity))
  );
}

function policyViolation(
  rule: PolicyRule,
  finding: Finding,
  exceptions: readonly PolicyException[],
  today: string,
): PolicyViolation[] {
  if (!matchesRule(rule, finding, today)) return [];
  return checkedViolation(
    rule.id,
    finding.id,
    finding.location.path,
    finding.detector,
    finding.ruleId,
    exceptions,
    today,
  );
}

function checkedViolation(
  rule: string,
  findingId: string,
  path: string,
  detector: string,
  ruleId: string,
  exceptions: readonly PolicyException[],
  today: string,
): PolicyViolation[] {
  const match = matchingPolicyException(exceptions, detector, ruleId, path, today);
  if (match && match.expires >= today) return [];
  const expired = match;
  return [
    {
      rule,
      findingId,
      path,
      ...(expired ? { expiredException: { expires: expired.expires, reason: expired.reason } } : {}),
    },
  ];
}

function predictionRuleId(runtime: string): string {
  return `${runtime}.runtime.predicted-eol`;
}

function predictionViolation(
  rule: PolicyRule,
  prediction: RuntimePrediction,
  exceptions: readonly PolicyException[],
  today: string,
): PolicyViolation[] {
  const minimum = rule["minimum-prediction-confidence"];
  const { estimate, runtime, path, line } = prediction;
  const { date, confidence, purl } = estimate;
  const ruleId = predictionRuleId(runtime);
  if (minimum === undefined || rule.severity !== undefined) return [];
  if (predictionConfidenceValues.indexOf(confidence) < predictionConfidenceValues.indexOf(minimum)) return [];
  if (rule.ecosystem !== undefined && !scanSelectorMatches(rule.ecosystem, runtime, ruleId)) return [];
  if (rule.path !== undefined && !matchesIgnorePattern([rule.path], path)) return [];
  if (!matchesDeadline(rule, date, today)) return [];
  return checkedViolation(rule.id, `predicted:${purl}:${path}:${line}`, path, runtime, ruleId, exceptions, today).map(
    (violation) => ({ ...violation, predicted: { date, confidence } }),
  );
}

/** Findings excepted from a rule that would otherwise apply to them. */
export function policySuppressedFindings(
  findings: readonly Finding[],
  policy: LifecyclePolicy | undefined,
  today: string,
  extraRules: readonly PolicyRule[] = [],
): Finding[] {
  const exceptions = policy?.exceptions;
  if (!exceptions?.length) return [];
  const rules = [...(policy?.rules ?? []), ...extraRules];
  return findings.filter((finding) => {
    const exception = matchingPolicyException(
      exceptions,
      finding.detector,
      finding.ruleId,
      finding.location.path,
      today,
    );
    return (
      exception !== undefined && exception.expires >= today && rules.some((rule) => matchesRule(rule, finding, today))
    );
  });
}

function applyPolicy(
  result: ScanResult,
  policy: LifecyclePolicy | undefined,
  today: string,
  extraRules: readonly PolicyRule[],
  predictions: readonly RuntimePrediction[] = [],
): ScanResult {
  if (policy === undefined && extraRules.length === 0) return result;
  const rules = [...(policy?.rules ?? []), ...extraRules];
  const exceptions = policy?.exceptions ?? [];
  const violations = rules.flatMap((rule) => [
    ...result.findings.flatMap((finding) => policyViolation(rule, finding, exceptions, today)),
    ...predictions.flatMap((prediction) => predictionViolation(rule, prediction, exceptions, today)),
  ]);
  return { ...result, policy: { violations } };
}

function predictionSelected(prediction: RuntimePrediction, result: ScanResult, ignore: readonly string[]): boolean {
  if (matchesIgnorePattern(ignore, prediction.path)) return false;
  const matches = (scope: string) =>
    scanSelectorMatches(scope, prediction.runtime, predictionRuleId(prediction.runtime));
  return (
    (!result.selection?.only?.length || result.selection.only.some(matches)) &&
    !result.selection?.exclude?.some(matches)
  );
}

/** Evaluate opted-in estimates only for a repository scan, using the same scope as its reviewed findings. */
export async function applyRepositoryPolicy(
  result: ScanResult,
  policy: LifecyclePolicy | undefined,
  today: string,
  extraRules: readonly PolicyRule[] = [],
  repository?: { ignore?: readonly string[] | undefined },
): Promise<ScanResult> {
  const requiresEstimates = policy?.rules.some(
    (rule) => rule["minimum-prediction-confidence"] !== undefined && rule.severity === undefined,
  );
  if (repository === undefined || !requiresEstimates) return applyPolicy(result, policy, today, extraRules);

  const { repositoryPredictionEvidence } = await import("./predicted/forecast.js");
  const matches = (await repositoryPredictionEvidence(result.root, today)).filter((prediction) =>
    predictionSelected(prediction, result, repository.ignore ?? []),
  );
  const unique = [
    ...new Map(
      matches.map((prediction) => [
        JSON.stringify([prediction.estimate.purl, prediction.path, prediction.line]),
        prediction,
      ]),
    ).values(),
  ].sort((a, b) => a.path.localeCompare(b.path) || a.line - b.line || a.estimate.purl.localeCompare(b.estimate.purl));
  return applyPolicy(result, policy, today, extraRules, unique);
}

export function policyViolationText(violation: PolicyViolation): string {
  const { rule, path, findingId, predicted, expiredException: expired } = violation;
  return (
    t("Policy rule {rule} failed for {path} ({id}).", { rule, path, id: findingId }) +
    (predicted
      ? ` ${t("Predicted date {date} ({confidence} confidence).", { date: predicted.date, confidence: predicted.confidence })}`
      : "") +
    (expired
      ? ` ${t("Exception expired on {date}: {reason}.", { date: expired.expires, reason: expired.reason })}`
      : "")
  );
}
