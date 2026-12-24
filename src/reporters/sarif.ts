import type { Finding, ScanResult, Severity } from "../domain.js";
import { VERSION } from "../version.js";
import { REPORTER_API_VERSION, compare, findingOrder, type Reporter, type ReporterOptions } from "./shared.js";

const SARIF_SCHEMA = "https://json.schemastore.org/sarif-2.1.0.json";
const SARIF_LEVEL: Record<Severity, "error" | "warning" | "note"> = {
  critical: "error",
  high: "error",
  medium: "warning",
  low: "note",
  info: "note",
};

const SECURITY_SEVERITY: Record<Severity, string> = {
  critical: "9.0",
  high: "7.0",
  medium: "4.0",
  low: "1.0",
  info: "0.0",
};

/** Help for a rule in code scanning: what to move to, by when, how, and the evidence behind the claim. */
function sarifHelp(finding: Finding): { text: string; markdown: string } {
  const text: string[] = [finding.title];
  const markdown: string[] = [`**${finding.title}**`];
  const add = (plain: string, rich = plain) => {
    text.push(plain);
    markdown.push(rich);
  };
  if (finding.replacement) add(`Replacement: ${finding.replacement}`, `**Replacement:** ${finding.replacement}`);
  if (finding.deadline) add(`Deadline: ${finding.deadline}`, `**Deadline:** ${finding.deadline}`);
  const migration = finding.migration;
  if (migration && migration.steps.length > 0) {
    const steps = migration.steps.map((step, index) => `${index + 1}. ${step.title}: ${step.instructions}`);
    add(["Migration:", ...steps].join("\n"), ["**Migration**", "", ...steps].join("\n"));
  }
  if (migration && migration.verification.length > 0) {
    add(
      ["Verify:", ...migration.verification.map((item) => `- ${item.command} (${item.purpose})`)].join("\n"),
      ["**Verify**", "", ...migration.verification.map((item) => `- \`${item.command}\`: ${item.purpose}`)].join("\n"),
    );
  }
  if (finding.sources.length > 0) {
    add(
      ["Sources:", ...finding.sources.map((source) => `- ${source.title}: ${source.url}`)].join("\n"),
      ["**Sources**", "", ...finding.sources.map((source) => `- [${source.title}](${source.url})`)].join("\n"),
    );
  }
  return { text: text.join("\n\n"), markdown: markdown.join("\n\n") };
}

function lifecycleProperties(finding: Finding) {
  return {
    severity: finding.severity,
    ...(finding.deadline ? { endOfLifeDate: finding.deadline } : {}),
    ...(finding.sources[0] ? { source: finding.sources[0].url } : {}),
    ...(finding.replacement ? { replacement: finding.replacement } : {}),
  };
}

/** One SARIF rule descriptor per rule id, taken from its first finding. */
function sarifRules(findings: readonly Finding[], ruleIds: readonly string[]) {
  return ruleIds.flatMap((ruleId) => {
    const finding = findings.find((candidate) => candidate.ruleId === ruleId);
    if (!finding) return [];
    return [
      {
        id: ruleId,
        name: ruleId,
        shortDescription: { text: finding.title },
        help: sarifHelp(finding),
        ...(finding.sources[0] ? { helpUri: finding.sources[0].url } : {}),
        defaultConfiguration: { level: SARIF_LEVEL[finding.severity] },
        properties: {
          tags: ["lifecycle", finding.detector],
          "security-severity": SECURITY_SEVERITY[finding.severity],
          offingLifecycle: lifecycleProperties(finding),
        },
      },
    ];
  });
}

/** One SARIF result for a finding. */
function sarifResult(finding: Finding, ruleIds: readonly string[], justification: string | undefined) {
  return {
    ruleId: finding.ruleId,
    ruleIndex: ruleIds.indexOf(finding.ruleId),
    level: SARIF_LEVEL[finding.severity],
    message: { text: finding.summary },
    locations: [
      {
        ...(finding.location.jsonPointer
          ? { logicalLocations: [{ fullyQualifiedName: finding.location.jsonPointer }] }
          : {}),
        physicalLocation: {
          artifactLocation: { uri: finding.location.path, uriBaseId: "%SRCROOT%" },
          ...(finding.location.line ? { region: { startLine: finding.location.line } } : {}),
        },
      },
    ],
    partialFingerprints: { "offingFindingId/v1": finding.id },
    ...(justification ? { suppressions: [{ kind: "external", status: "accepted", justification }] } : {}),
    properties: {
      confidence: finding.confidence,
      "security-severity": SECURITY_SEVERITY[finding.severity],
      offingLifecycle: lifecycleProperties(finding),
      ...(finding.effort ? { offingEffort: finding.effort } : {}),
      ...(finding.affectedPackages === undefined
        ? {}
        : { offingPackages: finding.packages ?? [], offingAffectedPackages: finding.affectedPackages }),
    },
  };
}

/** Include only fixed data facts and labeled advisory evidence in the run property bag. */
function reportProperties(result: ScanResult, options?: ReporterOptions) {
  const { data } = result;
  const predictions = options?.predictions;
  return {
    ...(data
      ? { offingData: { source: data.source, version: data.version, reviewedThrough: data.reviewedThrough } }
      : {}),
    ...(predictions?.length ? { offingPredictedEol: predictions } : {}),
  };
}

/**
 * Renders a scan as one SARIF 2.1.0 run. Output is deterministic: rules and results are sorted, paths are
 * repository-relative with forward slashes, and nothing machine-specific (root, time) is included. Only
 * locations and Offing's own rule text are written; no source content is uploaded.
 */
export function renderSarif(result: ScanResult, options?: ReporterOptions): string {
  const baseline = options?.sarifSuppressions?.baseline ?? [];
  const policy = options?.sarifSuppressions?.policy ?? [];
  const justifications = new Map([
    ...policy.map(({ id }) => [id, "Offing policy exception"] as const),
    ...baseline.map(({ id }) => [id, "Offing baseline"] as const),
  ]);
  const findings = [...result.findings, ...baseline].sort(findingOrder);
  const ruleIds = [...new Set(findings.map((finding) => finding.ruleId))].sort(compare);
  const rules = sarifRules(findings, ruleIds);

  const sarif = {
    $schema: SARIF_SCHEMA,
    version: "2.1.0",
    runs: [
      {
        tool: {
          driver: {
            name: "Offing",
            version: VERSION,
            informationUri: "https://github.com/velella-sh/offing",
            rules,
          },
        },
        automationDetails: { id: `${options?.sarifCategory ?? "offing"}/` },
        properties: { offingSarifProfile: "offing.sarif.v1", ...reportProperties(result, options) },
        results: findings.map((finding) => sarifResult(finding, ruleIds, justifications.get(finding.id))),
      },
    ],
  };
  return JSON.stringify(sarif, null, 2);
}

/** `--format sarif`: SARIF 2.1.0 for code scanning. */
export const sarifReporter: Reporter = {
  apiVersion: REPORTER_API_VERSION,
  id: "sarif",
  render: renderSarif,
};
